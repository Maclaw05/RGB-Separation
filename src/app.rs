use egui::{Pos2, Rect, Sense, Vec2};

use crate::proj_core::Bitmap;
use crate::proj_core::processing::{
    BitDepthReduction, ChannelSeparation, ColorSpace, MAX_REMOVED_BITS, modify, psnr, to_greyscale,
};

mod image_file;
mod image_view;
mod lab_settings;
use image_file::ImageFile;
use image_view::{Cell, ShownImage, paint_cell};
use lab_settings::LabSettings;

const DEFAULT_IMAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/images/spheres.png");

const DEFAULT_REDUCTION: BitDepthReduction = BitDepthReduction {
    luma_bits: 2,
    chroma_bits: 3,
};

const TOP_ROW_SHARE: f32 = 0.55;
const GAP: f32 = 8.0;

struct ChannelsResult {
    key: (u64, ChannelSeparation),
    images: Result<[ShownImage; 3], String>,
}

struct ReductionResult {
    key: (u64, BitDepthReduction),
    image: ShownImage,
    psnr: Option<f64>,
}

pub struct App {
    file: ImageFile,
    loaded: Option<Bitmap>,
    input: Option<ShownImage>,
    input_version: u64,
    color_space: ColorSpace,
    colored_channels: bool,
    lab: LabSettings,
    reduction: BitDepthReduction,
    channels: Option<ChannelsResult>,
    reduced: Option<ReductionResult>,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            file: ImageFile::new(DEFAULT_IMAGE),
            loaded: None,
            input: None,
            input_version: 0,
            color_space: ColorSpace::default(),
            colored_channels: true,
            lab: LabSettings::default(),
            reduction: DEFAULT_REDUCTION,
            channels: None,
            reduced: None,
        };
        if let Some(image) = app.file.load() {
            app.set_loaded(image);
        }
        app
    }

    fn set_loaded(&mut self, image: Bitmap) {
        self.loaded = Some(image.clone());
        self.set_input(image);
    }

    fn set_input(&mut self, image: Bitmap) {
        self.input = Some(ShownImage::new(image));
        self.input_version += 1;
    }

    fn separation(&self) -> ChannelSeparation {
        ChannelSeparation {
            space: self.color_space,
            profile: *self.lab.profile(),
            colored: self.colored_channels,
        }
    }

    fn update_results(&mut self) -> bool {
        let Some(input) = &self.input else {
            return false;
        };
        let mut updated = false;

        let key = (self.input_version, self.separation());
        if self
            .channels
            .as_ref()
            .is_none_or(|result| result.key != key)
        {
            let images = key
                .1
                .apply(&input.bitmap)
                .map(|images| images.map(ShownImage::new));
            self.channels = Some(ChannelsResult { key, images });
            updated = true;
        }

        let key = (self.input_version, self.reduction);
        if self.reduced.as_ref().is_none_or(|result| result.key != key) {
            let bitmap = self.reduction.apply(&input.bitmap);
            self.reduced = Some(ReductionResult {
                key,
                psnr: psnr(&input.bitmap, &bitmap),
                image: ShownImage::new(bitmap),
            });
            updated = true;
        }
        updated
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            section(ui, "Input image", |ui| self.input_ui(ui));
            section(ui, "Channel separation", |ui| self.channels_ui(ui));
            section(ui, "Lab settings", |ui| {
                ui.add_enabled_ui(self.color_space == ColorSpace::Lab, |ui| self.lab.ui(ui));
            });
            section(ui, "Bit depth reduction (YCbCr)", |ui| {
                self.reduction_ui(ui)
            });
            section(ui, "Save results", |ui| self.save_ui(ui));
        });
    }

    fn input_ui(&mut self, ui: &mut egui::Ui) {
        if let Some(image) = self.file.ui(ui) {
            self.set_loaded(image);
        }
        ui.horizontal_wrapped(|ui| {
            let modify_button = egui::Button::new("Modify");
            if ui
                .add_enabled(self.loaded.is_some(), modify_button)
                .on_hover_text(
                    "Grey squares (standard and 1/3 weights) and strips of colors \
                     interpolated in RGB and Lab at the bottom of the image",
                )
                .clicked()
                && let Some(loaded) = &self.loaded
            {
                let modified = modify(loaded);
                self.set_input(modified);
            }
            let to_grey = egui::Button::new("To greyscale");
            if ui.add_enabled(self.input.is_some(), to_grey).clicked()
                && let Some(input) = &self.input
            {
                let grey = to_greyscale(&input.bitmap);
                self.set_input(grey);
            }
            let restore = egui::Button::new("Restore original");
            if ui.add_enabled(self.loaded.is_some(), restore).clicked()
                && let Some(loaded) = &self.loaded
            {
                let original = loaded.clone();
                self.set_input(original);
            }
        });
    }

    fn channels_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Color space");
            egui::ComboBox::from_id_salt("color_space")
                .selected_text(self.color_space.name())
                .show_ui(ui, |ui| {
                    for space in ColorSpace::ALL {
                        ui.selectable_value(&mut self.color_space, space, space.name());
                    }
                });
        });
        ui.add_enabled_ui(self.color_space != ColorSpace::Hsv, |ui| {
            ui.checkbox(&mut self.colored_channels, "Cb, Cr and a, b in color")
                .on_hover_text(
                    "A gradient between two colors instead of shades of grey. \
                     H, S, V, Y and L are always shown in greyscale.",
                );
        });
    }

    fn reduction_ui(&mut self, ui: &mut egui::Ui) {
        ui.label("Bits removed from each component:");
        let bits = 0..=MAX_REMOVED_BITS;
        let reduction = &mut self.reduction;
        ui.add(egui::Slider::new(&mut reduction.luma_bits, bits.clone()).text("Y"));
        ui.add(egui::Slider::new(&mut reduction.chroma_bits, bits).text("Cb and Cr"));
        ui.label(format!(
            "Remaining: Y – {} b, Cb and Cr – {} b each, {} of 24 bits per pixel in total.",
            8 - reduction.luma_bits,
            8 - reduction.chroma_bits,
            reduction.bits_per_pixel()
        ));
        if let Some(reduced) = &self.reduced {
            match reduced.psnr {
                Some(psnr) => ui.label(format!("PSNR relative to the input image: {psnr:.2} dB")),
                None => ui.label("Identical to the input image (PSNR = ∞)."),
            }
            .on_hover_text(
                "Even with no bits removed the image may differ slightly: \
                 YCbCr components are rounded to 8 bits, which changes some pixels by ±1.",
            );
        }
    }

    fn save_ui(&mut self, ui: &mut egui::Ui) {
        let channels = self
            .channels
            .as_ref()
            .and_then(|result| Some((result.key.1.space, result.images.as_ref().ok()?)));
        let button = egui::Button::new("Save channels…");
        if ui.add_enabled(channels.is_some(), button).clicked()
            && let Some((space, images)) = channels
        {
            let bitmaps = images.each_ref().map(|image| &image.bitmap);
            self.file.save_channels(space.channel_names(), bitmaps);
        }

        let button = egui::Button::new("Save reduced image…");
        if ui.add_enabled(self.reduced.is_some(), button).clicked()
            && let Some(reduced) = &self.reduced
        {
            let BitDepthReduction {
                luma_bits,
                chroma_bits,
            } = reduced.key.1;
            let suffix = format!("Y-{luma_bits}b_CbCr-{chroma_bits}b");
            self.file.save_image(&suffix, &reduced.image.bitmap);
        }

        let button = egui::Button::new("Save input image…");
        if ui.add_enabled(self.input.is_some(), button).clicked()
            && let Some(input) = &self.input
        {
            self.file.save_image("input", &input.bitmap);
        }

        self.file.save_status_ui(ui);
    }

    fn images_ui(&mut self, ui: &mut egui::Ui) {
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, Sense::hover());

        let top_height = (area.height() - GAP) * TOP_ROW_SHARE;
        let top = Rect::from_min_size(area.min, Vec2::new(area.width(), top_height));
        let bottom = Rect::from_min_max(Pos2::new(area.min.x, top.max.y + GAP), area.max);
        let [input_rect, reduced_rect] = columns(top);

        let Some(input) = &mut self.input else {
            paint_cell(
                ui,
                top,
                "Input image",
                None,
                Cell::Message("Load an image in the settings panel."),
            );
            return;
        };
        paint_cell(ui, input_rect, "Input image", None, Cell::Image(input));

        if let Some(reduced) = &mut self.reduced {
            let BitDepthReduction {
                luma_bits,
                chroma_bits,
            } = reduced.key.1;
            let caption =
                format!("Reduced bit depth (Y: −{luma_bits} b, Cb, Cr: −{chroma_bits} b)");
            paint_cell(
                ui,
                reduced_rect,
                &caption,
                None,
                Cell::Image(&mut reduced.image),
            );
        }

        match &mut self.channels {
            Some(ChannelsResult {
                key: (_, separation),
                images: Ok(images),
            }) => {
                let names = separation.space.channel_names();
                let scales = separation.scales();
                let cells = columns::<3>(bottom).into_iter().zip(names).zip(&scales);
                for (((rect, name), scale), image) in cells.zip(images.iter_mut()) {
                    paint_cell(ui, rect, name, Some(scale), Cell::Image(image));
                }
            }
            Some(ChannelsResult {
                images: Err(err), ..
            }) => {
                let message = format!("Cannot separate channels: {err}");
                paint_cell(ui, bottom, "Channels", None, Cell::Error(&message));
            }
            None => {}
        }
    }
}

fn columns<const N: usize>(rect: Rect) -> [Rect; N] {
    let width = (rect.width() - GAP * (N - 1) as f32) / N as f32;
    std::array::from_fn(|i| {
        let left = rect.min.x + i as f32 * (width + GAP);
        Rect::from_min_size(Pos2::new(left, rect.min.y), Vec2::new(width, rect.height()))
    })
}

fn section(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show(ui, add_contents);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("settings")
            .default_size(340.0)
            .show(ui, |ui| self.settings_ui(ui));

        // The panel is drawn before the update, so the new PSNR shows up in the next frame.
        if self.update_results() {
            ui.ctx().request_repaint();
        }
        egui::CentralPanel::default().show(ui, |ui| self.images_ui(ui));
    }
}
