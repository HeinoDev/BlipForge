use anyhow::Result;
use blipforge::Blip;
use eframe::egui::{self, Color32, RichText, Ui, Vec2, vec2};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Format {
    #[default]
    Lua,
    JavaScript,
    Toml,
}

impl Format {
    pub fn render(self, blip: &Blip) -> Result<String> {
        let sprite = blip.validate()?;
        if self == Self::Toml {
            return Ok(format!("[[blips]]\n{}", toml::to_string_pretty(blip)?));
        }

        let [x, y, z] = blip.coords;
        let (declaration, end, label) = match self {
            Self::JavaScript => (
                "const",
                ";",
                blip.quoted_label()
                    .replace('\u{2028}', "\\u2028")
                    .replace('\u{2029}', "\\u2029"),
            ),
            _ => ("local", "", blip.quoted_label()),
        };
        Ok(format!(
            "{declaration} blip = AddBlipForCoord({x:?}, {y:?}, {z:?}){end}\n\
             SetBlipSprite(blip, {sprite}){end}\n\
             SetBlipDisplay(blip, 2){end}\n\
             SetBlipColour(blip, {}){end}\n\
             SetBlipScale(blip, {:?}){end}\n\
             SetBlipAsShortRange(blip, {}){end}\n\
             BeginTextCommandSetBlipName(\"STRING\"){end}\n\
             AddTextComponentSubstringPlayerName({label}){end}\n\
             EndTextCommandSetBlipName(blip){end}\n",
            blip.color, blip.scale, blip.short_range,
        ))
    }
}

pub fn code_dialog(ctx: &egui::Context, blip: &Blip, format: &mut Format) -> (bool, bool) {
    let mut copied = false;
    let response = egui::Modal::new(egui::Id::new("blip_code")).show(ctx, |ui| {
        ui.set_width(570.0);
        ui.heading("Blip code");
        ui.horizontal(|ui| {
            ui.selectable_value(format, Format::Lua, "Lua");
            ui.selectable_value(format, Format::JavaScript, "JavaScript");
            ui.selectable_value(format, Format::Toml, "TOML");
        });
        match format.render(blip) {
            Ok(code) => {
                egui::ScrollArea::both().max_height(280.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut code.as_str())
                            .font(egui::TextStyle::Monospace)
                            .desired_width(540.0)
                            .desired_rows(10)
                            .code_editor(),
                    );
                });
                ui.horizontal(|ui| {
                    if ui.button("Copy code").clicked() {
                        ctx.copy_text(code);
                        copied = true;
                        ui.close();
                    }
                    if ui.button("Close").clicked() {
                        ui.close();
                    }
                });
            }
            Err(error) => {
                ui.colored_label(Color32::LIGHT_RED, error.to_string());
                if ui.button("Close").clicked() {
                    ui.close();
                }
            }
        }
    });
    (response.should_close(), copied)
}

pub fn dropdown(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    let trigger = ui.add_sized(
        [width, 30.0],
        egui::Button::new(title)
            .right_text(egui::Atom::custom(ui.id().with("chevron"), vec2(12.0, 8.0)))
            .truncate(),
    );
    let center = trigger.rect.right_center() - vec2(15.0, 0.0);
    ui.painter().line(
        vec![
            center + vec2(-4.0, -2.0),
            center + vec2(0.0, 2.0),
            center + vec2(4.0, -2.0),
        ],
        egui::Stroke::new(1.5_f32, ui.style().interact(&trigger).text_color()),
    );
    let margin = 6;
    let frame = egui::Frame::popup(ui.style()).inner_margin(margin);
    egui::Popup::menu(&trigger)
        .width(trigger.rect.width())
        .frame(frame)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(trigger.rect.width() - 2.0 * f32::from(margin));
            ui.spacing_mut().item_spacing.y = 3.0;
            body(ui);
        });
}

pub enum Mark {
    Color(Color32),
    Sprite(Option<egui::TextureId>),
}

pub fn option(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    selected: bool,
    mark: Mark,
) -> egui::Response {
    let icon = ui.id().with("option-icon");
    let row = egui::Button::selectable(
        selected,
        (egui::Atom::custom(icon, Vec2::splat(14.0)), label.into()),
    )
    .right_text(egui::Atom::grow())
    .min_size(vec2(ui.available_width(), 26.0))
    .truncate()
    .atom_ui(ui);
    if let Some(rect) = row.rect(icon) {
        match mark {
            Mark::Color(color) => {
                ui.painter().rect_filled(rect.shrink(1.0), 3.0, color);
            }
            Mark::Sprite(Some(texture)) => {
                ui.painter().image(
                    texture,
                    rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            Mark::Sprite(None) => (),
        }
    }
    row.response
}

pub fn preview(
    ui: &mut Ui,
    texture: Option<&egui::TextureHandle>,
    color: Color32,
    scale: f32,
    title: String,
    subtitle: String,
) {
    egui::Frame::group(ui.style())
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, 8.0, Color32::from_rgb(18, 24, 31));
                let radius = if scale.is_finite() {
                    (scale * 13.0).clamp(7.0, 22.0)
                } else {
                    10.0
                };
                painter.circle_stroke(
                    rect.center(),
                    radius + 2.0,
                    egui::Stroke::new(2.0_f32, color),
                );
                if let Some(texture) = texture {
                    painter.image(
                        texture.id(),
                        egui::Rect::from_center_size(rect.center(), Vec2::splat(radius * 1.65)),
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    painter.circle_filled(rect.center(), 3.0, color);
                }
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(title).strong()).truncate());
                    ui.add(egui::Label::new(RichText::new(subtitle).weak()).truncate());
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_the_selected_blip_in_all_formats() {
        let blip = Blip::new("City \"Garage\" \\ East".into(), [1.0, 2.0, 3.0]);
        let lua = Format::Lua.render(&blip).unwrap();
        assert!(lua.starts_with("local blip = AddBlipForCoord(1.0, 2.0, 3.0)\n"));
        assert!(lua.contains(r#"AddTextComponentSubstringPlayerName("City \"Garage\" \\ East")"#));
        let js = Format::JavaScript.render(&blip).unwrap();
        assert!(js.starts_with("const blip = AddBlipForCoord(1.0, 2.0, 3.0);\n"));
        #[derive(serde::Deserialize)]
        struct Entries {
            blips: Vec<Blip>,
        }
        let config: Entries = toml::from_str(&Format::Toml.render(&blip).unwrap()).unwrap();
        assert_eq!(config.blips[0].label, blip.label);
    }
}
