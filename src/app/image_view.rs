//! Textures are thumbnails fitted to their cells: wgpu generates no mipmaps, so downscaling
//! on the GPU would cause aliasing.

use egui::{
    Align2, Color32, FontId, Mesh, Pos2, Rect, TextureFilter, TextureHandle, TextureOptions, Vec2,
};

use crate::proj_core::Bitmap;
use crate::proj_core::processing::ChannelScale;

const TEXTURE_OPTIONS: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    ..TextureOptions::LINEAR
};

const MAX_OVERSIZE: f32 = 1.5;
const GROWTH_MARGIN: f32 = 1.25;

const CAPTION_HEIGHT: f32 = 24.0;
const PADDING: f32 = 6.0;
const CORNER_RADIUS: f32 = 4.0;
const LEGEND_SIZE: Vec2 = Vec2::new(110.0, 10.0);

pub struct ShownImage {
    pub bitmap: Bitmap,
    texture: Option<TextureHandle>,
}

impl ShownImage {
    pub fn new(bitmap: Bitmap) -> Self {
        Self {
            bitmap,
            texture: None,
        }
    }

    fn paint(&mut self, ui: &egui::Ui, area: Rect) {
        let rect = fit(self.bitmap.size(), area);
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }
        let needed_width = rect.width() * ui.ctx().pixels_per_point();
        let texture = self.texture_for(ui.ctx(), needed_width);
        let full_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        ui.painter()
            .image(texture.id(), rect, full_uv, Color32::WHITE);
    }

    fn texture_for(&mut self, ctx: &egui::Context, needed_width: f32) -> &TextureHandle {
        let [width, height] = self.bitmap.size().map(|side| side as f32);
        let max_side = ctx.input(|input| input.max_texture_side) as f32;
        let widest = width.min(max_side).min(max_side * width / height);

        let current_width = self
            .texture
            .as_ref()
            .map(|texture| texture.size()[0] as f32);
        let too_small = |current: f32| current + 0.5 < needed_width.min(widest);
        let too_large = |current: f32| current > needed_width * MAX_OVERSIZE;
        if current_width.is_none_or(|current| too_small(current) || too_large(current)) {
            let target_width = (needed_width * GROWTH_MARGIN).min(widest).round().max(1.0);
            let thumbnail = self
                .bitmap
                .thumbnail(target_width as usize, max_side as usize);
            let image = egui::ColorImage::from_rgb(thumbnail.size(), thumbnail.as_bytes());
            match &mut self.texture {
                Some(texture) => texture.set(image, TEXTURE_OPTIONS),
                None => self.texture = Some(ctx.load_texture("image", image, TEXTURE_OPTIONS)),
            }
        }
        self.texture
            .as_ref()
            .expect("the texture has just been created")
    }
}

pub enum Cell<'a> {
    Image(&'a mut ShownImage),
    Message(&'a str),
    Error(&'a str),
}

pub fn paint_cell(
    ui: &egui::Ui,
    rect: Rect,
    caption: &str,
    scale: Option<&ChannelScale>,
    content: Cell<'_>,
) {
    if rect.width() <= 2.0 * PADDING || rect.height() <= CAPTION_HEIGHT + PADDING {
        return;
    }
    let painter = ui.painter();
    let visuals = ui.visuals();
    painter.rect_filled(rect, CORNER_RADIUS, visuals.extreme_bg_color);

    let caption_rect = Rect::from_min_max(
        rect.min + Vec2::splat(PADDING),
        Pos2::new(rect.max.x - PADDING, rect.min.y + CAPTION_HEIGHT),
    );
    let caption_end = painter.text(
        caption_rect.left_center(),
        Align2::LEFT_CENTER,
        caption,
        FontId::proportional(15.0),
        visuals.strong_text_color(),
    );
    if let Some(scale) = scale {
        paint_legend(ui, caption_rect, caption_end.right(), scale);
    }

    let area = Rect::from_min_max(
        Pos2::new(rect.min.x + PADDING, rect.min.y + CAPTION_HEIGHT + PADDING),
        rect.max - Vec2::splat(PADDING),
    );
    match content {
        Cell::Image(image) => image.paint(ui, area),
        Cell::Message(text) => paint_wrapped(ui, area, text, visuals.weak_text_color()),
        Cell::Error(text) => paint_wrapped(ui, area, text, visuals.error_fg_color),
    }
}

fn paint_legend(ui: &egui::Ui, caption_rect: Rect, caption_end: f32, scale: &ChannelScale) {
    let painter = ui.painter();
    let font = FontId::proportional(12.0);
    let color = ui.visuals().text_color();
    let max_label = painter.layout_no_wrap(format_value(scale.max), font.clone(), color);
    let min_label = painter.layout_no_wrap(format_value(scale.min), font, color);

    let gap = 4.0;
    let total = min_label.size().x + LEGEND_SIZE.x + max_label.size().x + 2.0 * gap;
    let left = caption_rect.right() - total;
    if left < caption_end + 2.0 * PADDING {
        return;
    }
    let center_y = caption_rect.center().y;
    let bar = Rect::from_min_size(
        Pos2::new(
            left + min_label.size().x + gap,
            center_y - LEGEND_SIZE.y / 2.0,
        ),
        LEGEND_SIZE,
    );

    let label_top = center_y - min_label.size().y / 2.0;
    painter.galley(Pos2::new(left, label_top), min_label, color);
    painter.galley(Pos2::new(bar.right() + gap, label_top), max_label, color);

    let [low, high] = [scale.low, scale.high].map(|[r, g, b]| Color32::from_rgb(r, g, b));
    let mut mesh = Mesh::default();
    mesh.colored_vertex(bar.left_top(), low);
    mesh.colored_vertex(bar.right_top(), high);
    mesh.colored_vertex(bar.right_bottom(), high);
    mesh.colored_vertex(bar.left_bottom(), low);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

fn paint_wrapped(ui: &egui::Ui, area: Rect, text: &str, color: Color32) {
    let painter = ui.painter();
    let galley = painter.layout(
        text.to_owned(),
        FontId::proportional(14.0),
        color,
        area.width(),
    );
    painter.galley(area.center() - galley.size() / 2.0, galley, color);
}

fn fit(size: [usize; 2], area: Rect) -> Rect {
    let size = Vec2::new(size[0] as f32, size[1] as f32);
    let scale = (area.width() / size.x).min(area.height() / size.y).max(0.0);
    Rect::from_center_size(area.center(), size * scale)
}

fn format_value(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}
