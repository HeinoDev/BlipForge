use eframe::egui::{Color32, Painter, Pos2, Rect, Response, Stroke, Ui, Vec2, pos2, vec2};

pub const URL: &str = "https://raw.githubusercontent.com/Rendererrr/gtaDiscoveryApi/d2e5d378078b72bc2af31c4db51c6ae2c2a01b4e/assets/map/road-8k.jpg";
const SIZE: f32 = 8192.0;
const OFFSET: Vec2 = vec2(3753.6, 5529.6);
const SCALE: Vec2 = vec2(0.66304, -0.656);

pub struct View {
    zoom: f32,
    center: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            center: Vec2::splat(0.5),
        }
    }
}

impl View {
    fn rect(&self, viewport: Rect) -> Rect {
        let size = viewport.width().min(viewport.height()) * self.zoom;
        Rect::from_min_size(viewport.center() - self.center * size, Vec2::splat(size))
    }

    pub fn update(&mut self, ui: &Ui, response: &Response) -> Rect {
        let viewport = response.rect;
        let map = self.rect(viewport);
        if response.dragged() {
            self.center -= response.drag_delta() / map.width();
        }
        if let Some(pointer) = response.hover_pos() {
            let delta = ui.input(|input| input.smooth_scroll_delta.y);
            let zoom = (self.zoom * (delta * 0.004).exp()).clamp(1.0, 20.0);
            if zoom != self.zoom {
                let relative = pointer - viewport.center();
                self.center += relative / map.width() * (1.0 - self.zoom / zoom);
                self.zoom = zoom;
            }
        }
        let size = self.rect(viewport).width();
        let margin = (viewport.size() / (2.0 * size)).min(Vec2::splat(0.5));
        self.center = self.center.clamp(margin, Vec2::splat(1.0) - margin);
        self.rect(viewport)
    }

    pub fn center_world(&self) -> [f32; 2] {
        to_world(self.center)
    }
}

pub fn screen(map: Rect, x: f32, y: f32) -> Pos2 {
    map.min + (vec2(x, y) * SCALE + OFFSET) / SIZE * map.width()
}

pub fn world(map: Rect, position: Pos2) -> [f32; 2] {
    to_world((position - map.min) / map.width())
}

fn to_world(uv: Vec2) -> [f32; 2] {
    let position = (uv * SIZE - OFFSET) / SCALE;
    [
        (position.x * 10.0).round() / 10.0,
        (position.y * 10.0).round() / 10.0,
    ]
}

pub fn draw_grid(painter: &Painter, map: Rect) {
    let painter = painter.with_clip_rect(map.intersect(painter.clip_rect()));
    painter.rect_filled(map, 0.0, Color32::from_rgb(28, 40, 50));
    for coordinate in (-5000..=8000).step_by(1000) {
        let value = coordinate as f32;
        let line = Stroke::new(
            1.0_f32,
            Color32::from_gray(if coordinate == 0 { 125 } else { 58 }),
        );
        let x = screen(map, value, 0.0).x;
        let y = screen(map, 0.0, value).y;
        painter.line_segment([pos2(x, map.top()), pos2(x, map.bottom())], line);
        painter.line_segment([pos2(map.left(), y), pos2(map.right(), y)], line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_a_published_landmark_in_both_directions() {
        let map = Rect::from_min_size(Pos2::ZERO, Vec2::splat(SIZE));
        let point = screen(map, -75.0, -825.0);
        assert!((point.x - 3703.872).abs() < 0.001);
        assert!((point.y - 6070.8).abs() < 0.001);
        assert_eq!(world(map, point), [-75.0, -825.0]);
    }
}
