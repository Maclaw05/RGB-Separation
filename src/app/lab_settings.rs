use std::ops::RangeInclusive;

use crate::proj_core::color::{ColorProfile, ILLUMINANTS, PROFILES, find_illuminant};

const CUSTOM: &str = "Custom";

const GAMMA_RANGE: RangeInclusive<f64> = 0.1..=5.0;
const MIN_Y: f64 = 1e-4;

pub struct LabSettings {
    preset: Option<usize>,
    profile: ColorProfile,
}

impl Default for LabSettings {
    fn default() -> Self {
        Self {
            preset: Some(0),
            profile: PROFILES[0].profile,
        }
    }
}

impl LabSettings {
    pub fn profile(&self) -> &ColorProfile {
        &self.profile
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let custom = self.preset.is_none();
        egui::Grid::new("lab_presets")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Color profile");
                self.profile_combo(ui);
                ui.end_row();

                ui.label("Illuminant");
                ui.add_enabled_ui(custom, |ui| self.illuminant_combo(ui));
                ui.end_row();
            });

        ui.add_enabled_ui(custom, |ui| self.values_ui(ui));
        if !custom {
            ui.weak(format!(
                "To edit the values, choose the “{CUSTOM}” profile."
            ));
        }
    }

    fn profile_combo(&mut self, ui: &mut egui::Ui) {
        let selected = self.preset.map_or(CUSTOM, |index| PROFILES[index].name);
        egui::ComboBox::from_id_salt("lab_profile")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (index, named) in PROFILES.iter().enumerate() {
                    if ui
                        .selectable_label(self.preset == Some(index), named.name)
                        .clicked()
                    {
                        self.preset = Some(index);
                        self.profile = named.profile;
                    }
                }
                if ui.selectable_label(self.preset.is_none(), CUSTOM).clicked() {
                    self.preset = None;
                }
            });
    }

    fn illuminant_combo(&mut self, ui: &mut egui::Ui) {
        let current = find_illuminant(self.profile.white).map(|illuminant| illuminant.name);
        egui::ComboBox::from_id_salt("lab_illuminant")
            .selected_text(current.unwrap_or(CUSTOM))
            .show_ui(ui, |ui| {
                for illuminant in &ILLUMINANTS {
                    let selected = current == Some(illuminant.name);
                    if ui.selectable_label(selected, illuminant.name).clicked() {
                        self.profile.white = illuminant.white;
                    }
                }
            });
    }

    fn values_ui(&mut self, ui: &mut egui::Ui) {
        let profile = &mut self.profile;
        egui::Grid::new("lab_values").num_columns(3).show(ui, |ui| {
            ui.label("Chromaticity");
            ui.label("x");
            ui.label("y");
            ui.end_row();

            let points = [
                ("Red", &mut profile.red),
                ("Green", &mut profile.green),
                ("Blue", &mut profile.blue),
                ("White point", &mut profile.white),
            ];
            for (name, point) in points {
                ui.label(name);
                ui.add(coordinate(&mut point.x, 0.0));
                ui.add(coordinate(&mut point.y, MIN_Y));
                ui.end_row();
            }

            ui.label("Gamma");
            ui.add(
                egui::DragValue::new(&mut profile.gamma)
                    .speed(0.01)
                    .range(GAMMA_RANGE)
                    .fixed_decimals(2),
            );
            ui.end_row();
        });
    }
}

fn coordinate(value: &mut f64, min: f64) -> egui::DragValue<'_> {
    egui::DragValue::new(value)
        .speed(0.0005)
        .range(min..=1.0)
        .fixed_decimals(5)
}
