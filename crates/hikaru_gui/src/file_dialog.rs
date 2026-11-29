#[cfg(not(target_arch = "wasm32"))]
pub use rfd::FileDialog;

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub struct FileDialog;

#[cfg(target_arch = "wasm32")]
impl FileDialog {
    pub fn new() -> Self {
        Self
    }

    pub fn set_title(self, _title: &str) -> Self {
        self
    }

    pub fn set_file_name(self, _file_name: impl Into<String>) -> Self {
        self
    }

    pub fn set_directory<P: AsRef<std::path::Path>>(self, _path: P) -> Self {
        self
    }

    pub fn add_filter(self, _name: &str, _extensions: &[&str]) -> Self {
        self
    }

    pub fn pick_file(self) -> Option<std::path::PathBuf> {
        None
    }

    pub fn save_file(self) -> Option<std::path::PathBuf> {
        None
    }

    pub fn pick_folder(self) -> Option<std::path::PathBuf> {
        None
    }
}
