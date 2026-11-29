use std::sync::atomic::AtomicU64;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hikaru_audio_engine::{AudioEngine, EngineMode};
use hikaru_core::SampleRate;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::app::HikaruApp;
use crate::audio_proxy::{AudioProxy, GuiCommand};

static DEFAULT_WAVETABLE: [f32; 2048] = [0.0; 2048];

struct WebHikaruApp {
    inner: HikaruApp,
    rx: Receiver<GuiCommand>,
    engine: Arc<Mutex<AudioEngine<'static>>>,
    audio_started: bool,
    stream: Option<cpal::Stream>,
}

impl WebHikaruApp {
    fn maybe_start_audio(&mut self, ctx: &egui::Context) {
        if self.audio_started {
            return;
        }
        let has_gesture = ctx.input(|i| {
            i.pointer.any_pressed()
                || i.pointer.any_released()
                || !i.keys_down.is_empty()
                || i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::PointerButton { .. }
                            | egui::Event::Touch { .. }
                            | egui::Event::Key { .. }
                    )
                })
        });
        if !has_gesture {
            return;
        }
        self.audio_started = true;
        match init_webaudio_stream(self.engine.clone()) {
            Ok((stream, sr)) => {
                self.stream = Some(stream);
                self.inner.sync_hardware_sample_rate(sr);
            }
            Err(err) => {
                web_sys::console::warn_1(&format!("[Hikaru WebAudio] {err}").into());
            }
        }
    }

    fn drain_commands(&mut self) {
        while let Ok(command) = self.rx.try_recv() {
            let Ok(mut engine) = self.engine.lock() else {
                continue;
            };
            match command {
                GuiCommand::SetAppMode(is_studio) => {
                    engine.set_mode(if is_studio {
                        EngineMode::OpenStudio
                    } else {
                        EngineMode::OpenLive
                    });
                }
                GuiCommand::Play => engine.play(),
                GuiCommand::Pause => engine.pause(),
                GuiCommand::Stop => engine.stop(),
                GuiCommand::Seek { sample_count } => {
                    let secs = sample_count as f32 / engine.sample_rate;
                    engine.seek(secs);
                }
                GuiCommand::MoveMatrixClip {
                    src_track,
                    src_scene,
                    dst_track,
                    dst_scene,
                } => {
                    engine.move_matrix_clip(src_track, src_scene, dst_track, dst_scene);
                }
                GuiCommand::ClearMatrixSlot {
                    track_idx,
                    scene_idx,
                } => {
                    engine.clear_matrix_slot(track_idx, scene_idx);
                }
                GuiCommand::UpdateClipBounds {
                    clip_id,
                    track_index,
                    scene_index,
                    position_secs,
                    duration_secs,
                    offset_secs,
                } => {
                    engine.update_clip_bounds(
                        clip_id,
                        track_index,
                        scene_index,
                        position_secs,
                        duration_secs,
                        offset_secs,
                    );
                }
                GuiCommand::StopPreview => engine.preview_player.stop(),
                GuiCommand::SetPreviewVolume(vol) => engine.preview_player.set_volume(vol),
                _ => {}
            }
        }
    }
}

impl eframe::App for WebHikaruApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.maybe_start_audio(ctx);
        self.drain_commands();
        self.inner.update(ctx, frame);
    }
}

fn init_webaudio_stream(
    engine: Arc<Mutex<AudioEngine<'static>>>,
) -> Result<(cpal::Stream, f32), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "No WebAudio output device available".to_string())?;
    let supported_config = device
        .default_output_config()
        .map_err(|e| format!("default_output_config: {e}"))?;
    let sr = supported_config.sample_rate() as f32;
    let stream_config = cpal::StreamConfig {
        channels: supported_config.channels(),
        sample_rate: supported_config.sample_rate(),
        buffer_size: cpal::BufferSize::Default,
    };

    if let Ok(mut lock) = engine.lock() {
        lock.set_sample_rate(sr);
    }

    let engine_cb = engine.clone();
    let stream = device
        .build_output_stream(
            stream_config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                data.fill(0.0);
                if let Ok(mut lock) = engine_cb.try_lock() {
                    let mut buffer = hikaru_core::AudioBuffer { samples: data };
                    lock.process(&mut buffer);
                }
            },
            |err| {
                web_sys::console::error_1(&format!("[Hikaru WebAudio Error] {err}").into());
            },
            None,
        )
        .map_err(|e| format!("build_output_stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("stream.play: {e}"))?;

    Ok((stream, sr))
}

#[wasm_bindgen]
pub async fn start(canvas_id: &str) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No document"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str(&format!("Missing canvas #{canvas_id}")))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;

    let (tx, rx) = channel();
    let audio_proxy = AudioProxy::new(tx);
    let sample_rate = SampleRate::new(44100.0);
    let position_clock = Arc::new(AtomicU64::new(0));

    let mut engine = AudioEngine::new(sample_rate, &DEFAULT_WAVETABLE, position_clock.clone());
    engine.set_mode(EngineMode::OpenLive);
    engine.set_global_launch_quantization(hikaru_sequencer::quantizer::QuantizationGrid::Bar);
    let output_level_bits = engine.output_level_bits.clone();
    let engine_arc = Arc::new(Mutex::new(engine));

    let web_options = eframe::WebOptions::default();

    eframe::WebRunner::new()
        .start(
            canvas,
            web_options,
            Box::new(move |cc| {
                crate::theme::apply_theme(&cc.egui_ctx);
                crate::ui::bitwig_wgpu::install_render_resources(cc.wgpu_render_state.as_ref());

                let mut app = HikaruApp::build(
                    audio_proxy,
                    None,
                    position_clock,
                    output_level_bits,
                    Some(engine_arc.clone()),
                );
                app.state
                    .wavetable_viewport
                    .spawn_connect(Some(cc.egui_ctx.clone()));
                app.sync_hardware_sample_rate(44100.0);

                Ok(Box::new(WebHikaruApp {
                    inner: app,
                    rx,
                    engine: engine_arc,
                    audio_started: false,
                    stream: None,
                }))
            }),
        )
        .await?;

    Ok(())
}
