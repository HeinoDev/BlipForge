#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod creator;
mod images;
mod map;

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use blipforge::{Blip, Config, Sprite, catalog};
use clap::Parser;
use eframe::egui::{self, Color32, RichText, Stroke, vec2};

use images::Images;

#[derive(Parser)]
struct Args {
    config: Option<PathBuf>,
}

struct Editor {
    config: Config,
    path: Option<PathBuf>,
    selected: Option<usize>,
    moving: bool,
    dirty: bool,
    status: Option<(bool, String)>,
    sprites: Vec<catalog::SpriteEntry>,
    colors: Vec<(u8, &'static str, Color32)>,
    images: Images,
    map: map::View,
    query: String,
    code_open: bool,
    format: creator::Format,
}

fn main() -> eframe::Result {
    let args = Args::parse();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "BlipForge Editor",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut(|style| {
                style.spacing.item_spacing = vec2(8.0, 7.0);
                style.spacing.button_padding = vec2(10.0, 6.0);
                style.visuals.panel_fill = Color32::from_rgb(25, 30, 38);
                style.visuals.window_fill = Color32::from_rgb(31, 37, 46);
                style.visuals.faint_bg_color = Color32::from_rgb(31, 37, 46);
                style.visuals.extreme_bg_color = Color32::from_rgb(17, 22, 29);
                style.visuals.selection.bg_fill = Color32::from_rgb(44, 81, 103);
                style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(42, 49, 60);
            });
            Ok(Box::new(Editor::new(args.config.as_deref())))
        }),
    )
}

impl Editor {
    fn new(path: Option<&Path>) -> Self {
        let mut editor = Self {
            config: Config {
                resource: "my_blips".into(),
                blips: Vec::new(),
            },
            path: None,
            selected: None,
            moving: false,
            dirty: false,
            status: None,
            sprites: catalog::sprites().collect(),
            colors: colors(),
            images: Images::default(),
            map: map::View::default(),
            query: String::new(),
            code_open: false,
            format: creator::Format::default(),
        };
        if let Some(path) = path {
            let result = editor.open(path);
            editor.report(result);
        }
        editor
    }

    fn open(&mut self, path: &Path) -> Result<String> {
        let config = Config::read(path)?;
        self.selected = if config.blips.is_empty() {
            None
        } else {
            Some(0)
        };
        self.config = config;
        self.path = Some(path.to_owned());
        self.query.clear();
        self.moving = false;
        self.dirty = false;
        Ok(format!("Opened {}", path.display()))
    }

    fn save(&mut self, path: &Path) -> Result<String> {
        let text = toml::to_string_pretty(&self.config)?;
        let parent = path
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut file = tempfile::NamedTempFile::new_in(parent).with_context(|| {
            format!("could not create a temporary file in {}", parent.display())
        })?;
        file.write_all(text.as_bytes())?;
        file.persist(path)
            .with_context(|| format!("could not save {}", path.display()))?;
        self.path = Some(path.to_owned());
        self.dirty = false;
        Ok(format!("Saved {}", path.display()))
    }

    fn report(&mut self, result: Result<String>) {
        self.status = Some(match result {
            Ok(message) => (true, message),
            Err(error) => (false, format!("{error:#}")),
        });
    }

    fn add_blip(&mut self, [x, y]: [f32; 2]) {
        let index = self.config.blips.len();
        self.config
            .blips
            .push(Blip::new(format!("Blip {}", index + 1), [x, y, 0.0]));
        self.selected = Some(index);
        self.moving = false;
        self.dirty = true;
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("BlipForge");
            ui.separator();
            ui.label("Resource");
            self.dirty |= ui
                .add(egui::TextEdit::singleline(&mut self.config.resource).desired_width(140.0))
                .changed();
            if self.dirty {
                ui.label(RichText::new("Unsaved").color(Color32::LIGHT_YELLOW));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let export = egui::Button::new(RichText::new("Export resource…").strong())
                    .fill(Color32::from_rgb(39, 84, 105));
                if ui
                    .add_enabled(!self.config.blips.is_empty(), export)
                    .clicked()
                {
                    let validation = self.config.render_client();
                    if let Err(error) = validation {
                        self.report(Err(error));
                    } else if let Some(path) = rfd::FileDialog::new()
                        .set_title("Choose the FiveM resources folder")
                        .pick_folder()
                    {
                        let result = self.config.export(&path).map(|folder| {
                            format!(
                                "Exported {}  |  ensure {}",
                                folder.display(),
                                self.config.resource
                            )
                        });
                        self.report(result);
                    }
                }
                if ui.button("Save TOML…").clicked() {
                    let mut dialog = rfd::FileDialog::new().add_filter("BlipForge TOML", &["toml"]);
                    if let Some(path) = &self.path {
                        if let Some(dir) = path.parent() {
                            dialog = dialog.set_directory(dir);
                        }
                        if let Some(name) = path.file_name() {
                            dialog = dialog.set_file_name(name.to_string_lossy());
                        }
                    } else {
                        dialog = dialog.set_file_name("blips.toml");
                    }
                    if let Some(mut path) = dialog.save_file() {
                        if path.extension().is_none() {
                            path.set_extension("toml");
                            if path.exists() {
                                self.report(Err(anyhow::anyhow!(
                                    "Select {} to confirm replacement",
                                    path.display()
                                )));
                                return;
                            }
                        }
                        let result = self.save(&path);
                        self.report(result);
                    }
                }
                if ui.button("Open TOML…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("BlipForge TOML", &["toml"])
                        .pick_file()
                    && (!self.dirty || confirm_discard())
                {
                    let result = self.open(&path);
                    self.report(result);
                }
            });
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Blips");
            ui.weak(self.config.blips.len().to_string());
        });
        if ui
            .add_sized(
                [ui.available_width(), 30.0],
                egui::Button::new("+ Add blip"),
            )
            .on_hover_text("Place a blip at the center of the map")
            .clicked()
        {
            self.add_blip(self.map.center_world());
        }
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for (index, blip) in self.config.blips.iter().enumerate() {
                    let color = self.color(blip.color);
                    let label = if blip.label.trim().is_empty() {
                        "Untitled"
                    } else {
                        &blip.label
                    };
                    if creator::option(
                        ui,
                        label,
                        self.selected == Some(index),
                        creator::Mark::Color(color),
                    )
                    .on_hover_text(label)
                    .clicked()
                    {
                        self.selected = Some(index);
                        self.query.clear();
                        self.moving = false;
                    }
                }
            });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Blip creator");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(self.selected.is_some(), egui::Button::new("Code…"))
                    .clicked()
                {
                    self.code_open = true;
                }
            });
        });
        let Some(index) = self.selected else {
            ui.weak("Click the map to place a blip, or select one from the list.");
            return;
        };

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let blip = &mut self.config.blips[index];
                let selected_id = blip.sprite.resolve().ok();
                let sprite = self
                    .sprites
                    .iter()
                    .find(|entry| Some(entry.id) == selected_id);
                let sprite_title = sprite.map_or_else(
                    || "Choose a sprite".into(),
                    |entry| format!("{} · {}", entry.id, sprite_name(entry.name)),
                );
                let color = self.colors.iter().find(|(id, _, _)| *id == blip.color);
                let tint = color.map_or(Color32::WHITE, |(_, _, color)| *color);
                let color_title = color.map_or_else(
                    || blip.color.to_string(),
                    |(id, name, _)| format!("{id} · {name}"),
                );
                let texture =
                    sprite.and_then(|entry| self.images.texture(ui.ctx(), entry.image_url, false));
                creator::preview(
                    ui,
                    texture,
                    tint,
                    blip.scale,
                    if blip.label.trim().is_empty() {
                        "Untitled".into()
                    } else {
                        blip.label.clone()
                    },
                    format!("{sprite_title}  /  {:.2}×", blip.scale),
                );

                ui.label("Name");
                self.dirty |= ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::TextEdit::singleline(&mut blip.label),
                    )
                    .changed();

                ui.label("Sprite");
                creator::dropdown(ui, &sprite_title, |ui| {
                    let query = ui.add_sized(
                        [ui.available_width(), 28.0],
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Search by name or ID"),
                    );
                    let matches: Vec<_> = catalog::search(&self.query).collect();
                    if matches.is_empty() {
                        ui.weak("No matching sprites");
                    }
                    let mut scroll = egui::ScrollArea::vertical().max_height(230.0);
                    if query.changed() {
                        scroll = scroll.vertical_scroll_offset(0.0);
                    }
                    scroll.show_rows(ui, 26.0, matches.len(), |ui, rows| {
                        for entry in &matches[rows] {
                            let texture = self
                                .images
                                .texture(ui.ctx(), entry.image_url, false)
                                .map(egui::TextureHandle::id);
                            let name = format!("{} · {}", entry.id, sprite_name(entry.name));
                            if creator::option(
                                ui,
                                &name,
                                Some(entry.id) == selected_id,
                                creator::Mark::Sprite(texture),
                            )
                            .on_hover_text(name)
                            .clicked()
                            {
                                blip.sprite = Sprite::Id(entry.id);
                                self.dirty = true;
                                ui.close();
                            }
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.label("Color");
                    swatch(ui, tint);
                });
                creator::dropdown(ui, &color_title, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(230.0)
                        .show(ui, |ui| {
                            for (id, name, color) in &self.colors {
                                if creator::option(
                                    ui,
                                    format!("{id} · {name}"),
                                    blip.color == *id,
                                    creator::Mark::Color(*color),
                                )
                                .clicked()
                                {
                                    self.dirty |= blip.color != *id;
                                    blip.color = *id;
                                    ui.close();
                                }
                            }
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("Scale");
                    self.dirty |= ui
                        .add_sized(
                            [74.0, 27.0],
                            egui::DragValue::new(&mut blip.scale)
                                .speed(0.02)
                                .max_decimals(3),
                        )
                        .changed();
                    self.dirty |= ui
                        .checkbox(&mut blip.short_range, "Short range")
                        .on_hover_text("Show on the minimap when nearby")
                        .changed();
                });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Coordinates");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .selectable_label(
                                self.moving,
                                if self.moving {
                                    "Cancel move"
                                } else {
                                    "Move on map"
                                },
                            )
                            .clicked()
                        {
                            self.moving = !self.moving;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
                    for (axis, coordinate) in ["X", "Y", "Z"].into_iter().zip(&mut blip.coords) {
                        let field = ui.add_sized(
                            [width, 28.0],
                            egui::DragValue::new(coordinate)
                                .speed(0.1)
                                .max_decimals(3)
                                .prefix(format!("{axis} ")),
                        );
                        self.dirty |= field.changed();
                        if axis == "Z" {
                            field.on_hover_text("Enter the in-game elevation");
                        }
                    }
                });
                ui.separator();
                let (copy, remove) = ui
                    .horizontal(|ui| {
                        let copy = ui.button("Copy Lua").clicked();
                        let remove = ui
                            .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.button("Remove blip").clicked()
                            })
                            .inner;
                        (copy, remove)
                    })
                    .inner;
                if copy {
                    let result = creator::Format::Lua.render(blip).map(|code| {
                        ui.ctx().copy_text(code);
                        "Copied blip Lua".to_owned()
                    });
                    self.report(result);
                }
                if remove {
                    self.config.blips.remove(index);
                    self.selected = (!self.config.blips.is_empty())
                        .then(|| index.min(self.config.blips.len() - 1));
                    self.moving = false;
                    self.code_open = false;
                    self.dirty = true;
                }
            });
    }

    fn map(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("San Andreas");
            if self.moving {
                ui.label("Click the new position");
            } else {
                ui.weak("Click to place · Drag to pan · Scroll to zoom");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Reset view").clicked() {
                    self.map = map::View::default();
                }
            });
        });

        let (response, painter) =
            ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = self.map.update(ui, &response);
        painter.rect_filled(response.rect, 4.0, Color32::from_rgb(18, 26, 34));
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        if let Some(texture) = self.images.texture(ui.ctx(), map::URL, true) {
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        } else {
            map::draw_grid(&painter, rect);
        }

        let mut hovered = None;
        let pointer = response.hover_pos().filter(|point| rect.contains(*point));
        for (index, blip) in self.config.blips.iter().enumerate() {
            let position = map::screen(rect, blip.coords[0], blip.coords[1]);
            if !response.rect.contains(position) || !rect.contains(position) {
                continue;
            }
            if let Some(point) = pointer {
                let distance = point.distance_sq(position);
                if distance < 13.0_f32.powi(2)
                    && hovered.is_none_or(|(_, closest)| distance <= closest)
                {
                    hovered = Some((index, distance));
                }
            }
            let selected = Some(index) == self.selected;
            let radius = if selected { 12.0 } else { 10.0 };
            let color = self.color(blip.color);
            painter.circle(
                position,
                radius,
                Color32::from_rgb(26, 33, 41),
                Stroke::new(if selected { 3.0_f32 } else { 2.0_f32 }, color),
            );
            if let Some(entry) = blip
                .sprite
                .resolve()
                .ok()
                .and_then(|id| self.sprites.iter().find(|sprite| sprite.id == id))
                && let Some(texture) = self.images.texture(ui.ctx(), entry.image_url, false)
            {
                painter.image(
                    texture.id(),
                    egui::Rect::from_center_size(position, vec2(13.0, 13.0)),
                    uv,
                    Color32::WHITE,
                );
            } else {
                painter.circle_filled(position, 3.0, color);
            }
        }

        if let Some(point) = pointer {
            let coordinates = map::world(rect, point);
            if response.clicked() {
                if self.moving
                    && let Some(index) = self.selected
                {
                    self.config.blips[index].coords[..2].copy_from_slice(&coordinates);
                    self.dirty = true;
                    self.moving = false;
                } else if let Some((index, _)) = hovered {
                    self.selected = Some(index);
                    self.query.clear();
                } else {
                    self.add_blip(coordinates);
                }
            }
            response
                .clone()
                .on_hover_cursor(if hovered.is_some() && !self.moving {
                    egui::CursorIcon::PointingHand
                } else {
                    egui::CursorIcon::Crosshair
                });
            let [x, y] = coordinates;
            let text = hovered.map_or_else(
                || format!("X {x:.1}    Y {y:.1}"),
                |(index, _)| self.config.blips[index].label.clone(),
            );
            let position = response.rect.left_bottom() + vec2(10.0, -10.0);
            let galley =
                painter.layout_no_wrap(text, egui::FontId::monospace(13.0), Color32::WHITE);
            let label =
                egui::Rect::from_min_size(position - vec2(0.0, galley.size().y), galley.size());
            painter.rect_filled(label.expand(4.0), 4.0, Color32::from_rgb(18, 26, 34));
            painter.galley(label.min, galley, Color32::WHITE);
        }
    }

    fn color(&self, id: u8) -> Color32 {
        self.colors
            .iter()
            .find(|(color_id, _, _)| *color_id == id)
            .map_or(Color32::WHITE, |(_, _, color)| *color)
    }
}

impl eframe::App for Editor {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.dirty && ctx.input(|input| input.viewport().close_requested()) && !confirm_discard()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| self.header(ui));
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some((success, message)) = &self.status {
                    ui.colored_label(
                        if *success {
                            Color32::LIGHT_GREEN
                        } else {
                            Color32::LIGHT_RED
                        },
                        message,
                    );
                    if ui.small_button("Dismiss").clicked() {
                        self.status = None;
                    }
                }
                if self.images.failed(map::URL) {
                    ui.label("Map unavailable. Showing coordinate grid.");
                    if ui.small_button("Retry map").clicked() {
                        self.images.retry(map::URL);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.hyperlink_to(
                        "Map © Rockstar Games",
                        "https://github.com/Rendererrr/gtaDiscoveryApi#world-map-domain",
                    );
                });
            });
        });
        egui::SidePanel::left("blips")
            .resizable(false)
            .exact_width(178.0)
            .show(ctx, |ui| self.list(ui));
        egui::SidePanel::right("inspector")
            .resizable(false)
            .exact_width(324.0)
            .show(ctx, |ui| self.inspector(ui));
        egui::CentralPanel::default().show(ctx, |ui| self.map(ui));
        if self.code_open
            && let Some(index) = self.selected
        {
            let (closed, copied) =
                creator::code_dialog(ctx, &self.config.blips[index], &mut self.format);
            self.code_open = !closed;
            if copied {
                self.report(Ok("Copied blip code".into()));
            }
        }
    }
}

fn confirm_discard() -> bool {
    rfd::MessageDialog::new()
        .set_title("Unsaved blips")
        .set_description("Discard changes to this project?")
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}

fn colors() -> Vec<(u8, &'static str, Color32)> {
    include_str!("colors.tsv")
        .lines()
        .map(|line| {
            let (id, color) = line.split_once('\t').expect("color row");
            let (name, rgb) = color.split_once('\t').expect("color name");
            let rgb = u32::from_str_radix(rgb, 16).expect("color hex");
            (
                id.parse().expect("color ID"),
                name,
                Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
            )
        })
        .collect()
}

fn swatch(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 3.0, color);
}

fn sprite_name(name: &str) -> String {
    name.trim_start_matches("radar_").replace('_', " ")
}
