use std::path::{Path, PathBuf};

use crate::proj_core::Bitmap;

const IMAGE_EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];

const DEFAULT_STEM: &str = "image";

pub struct ImageFile {
    path: String,
    loaded: Option<PathBuf>,
    load_status: Option<Result<String, String>>,
    save_status: Option<Result<String, String>>,
}

impl ImageFile {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            loaded: None,
            load_status: None,
            save_status: None,
        }
    }

    pub fn load(&mut self) -> Option<Bitmap> {
        let path = PathBuf::from(self.path.trim());
        match Bitmap::load(&path) {
            Ok(image) => {
                self.load_status = Some(Ok(format!(
                    "Loaded image: {} × {} pixels",
                    image.width(),
                    image.height()
                )));
                self.loaded = Some(path);
                Some(image)
            }
            Err(err) => {
                self.load_status = Some(Err(err));
                None
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> Option<Bitmap> {
        let path_field = ui.add(
            egui::TextEdit::singleline(&mut self.path)
                .hint_text("path to a .png or .jpg file")
                .desired_width(f32::INFINITY),
        );
        let mut load = path_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        ui.horizontal(|ui| {
            load |= ui.button("Load").clicked();
            if ui.button("Choose file…").clicked()
                && let Some(path) = self.pick_file()
            {
                self.path = path.display().to_string();
                load = true;
            }
        });

        let image = if load { self.load() } else { None };
        status_ui(ui, self.load_status.as_ref());
        image
    }

    pub fn save_status_ui(&self, ui: &mut egui::Ui) {
        status_ui(ui, self.save_status.as_ref());
    }

    pub fn save_channels(&mut self, names: [&str; 3], channels: [&Bitmap; 3]) {
        let Some(dir) = self
            .dialog("Choose a folder for the channel images")
            .pick_folder()
        else {
            return;
        };
        let stem = self.stem();
        let result = names
            .iter()
            .zip(channels)
            .try_for_each(|(name, image)| image.save(&dir.join(format!("{stem}_{name}.png"))));
        self.save_status = Some(
            result.map(|()| format!("Saved channels {} in {}", names.join(", "), dir.display())),
        );
    }

    pub fn save_image(&mut self, suffix: &str, image: &Bitmap) {
        let Some(mut path) = self
            .dialog("Save image")
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .set_file_name(format!("{}_{suffix}.png", self.stem()))
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("png");
        }
        self.save_status = Some(
            image
                .save(&path)
                .map(|()| format!("Saved {}", path.display())),
        );
    }

    fn pick_file(&self) -> Option<PathBuf> {
        self.dialog("Choose an image")
            .add_filter("Images", &IMAGE_EXTENSIONS)
            .add_filter("All files", &["*"])
            .pick_file()
    }

    fn dialog(&self, title: &str) -> rfd::FileDialog {
        let dialog = rfd::FileDialog::new().set_title(title);
        match self.directory() {
            Some(dir) => dialog.set_directory(dir),
            None => dialog,
        }
    }

    fn directory(&self) -> Option<&Path> {
        self.loaded
            .as_deref()
            .unwrap_or(Path::new(self.path.trim()))
            .parent()
            .filter(|dir| dir.is_dir())
    }

    fn stem(&self) -> String {
        self.loaded
            .as_deref()
            .and_then(Path::file_stem)
            .map_or_else(
                || DEFAULT_STEM.to_owned(),
                |stem| stem.to_string_lossy().into_owned(),
            )
    }
}

fn status_ui(ui: &mut egui::Ui, status: Option<&Result<String, String>>) {
    match status {
        Some(Ok(message)) => {
            ui.label(message);
        }
        Some(Err(message)) => {
            ui.colored_label(ui.visuals().error_fg_color, message);
        }
        None => {}
    }
}
