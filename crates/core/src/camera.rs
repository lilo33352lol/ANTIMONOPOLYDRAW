use kurbo::{Point, Rect, Vec2};

/// Camera mapping between infinite document world space (mm, Y-down matching screen/Corel layout)
/// and viewport screen space (logical pixels relative to the canvas rect origin).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// World coordinate (mm) located at the center of the canvas viewport.
    pub center_mm: Point,
    /// Scale factor in screen pixels per millimeter.
    pub px_per_mm: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center_mm: Point::new(105.0, 148.5), // Center of A4 portrait
            px_per_mm: 2.5,
        }
    }
}

impl Camera {
    pub const MIN_PX_PER_MM: f64 = 0.05;
    pub const MAX_PX_PER_MM: f64 = 400.0;

    /// Convert a world coordinate (mm) to viewport-local screen pixels.
    pub fn world_to_screen(&self, world_mm: Point, viewport_size_px: Vec2) -> Point {
        let half = viewport_size_px * 0.5;
        Point::new(
            (world_mm.x - self.center_mm.x) * self.px_per_mm + half.x,
            (world_mm.y - self.center_mm.y) * self.px_per_mm + half.y,
        )
    }

    /// Convert a viewport-local screen coordinate (px) to world coordinate (mm).
    pub fn screen_to_world(&self, screen_px: Point, viewport_size_px: Vec2) -> Point {
        let half = viewport_size_px * 0.5;
        Point::new(
            (screen_px.x - half.x) / self.px_per_mm + self.center_mm.x,
            (screen_px.y - half.y) / self.px_per_mm + self.center_mm.y,
        )
    }

    /// Pan camera by a screen-space drag delta (in pixels).
    pub fn pan_by_screen_delta(&mut self, delta_px: Vec2) {
        self.center_mm.x -= delta_px.x / self.px_per_mm;
        self.center_mm.y -= delta_px.y / self.px_per_mm;
    }

    /// Zoom around a fixed screen-space anchor (e.g. cursor position) so the world point
    /// under the cursor stays stationary.
    pub fn zoom_at(&mut self, factor: f64, anchor_px: Point, viewport_size_px: Vec2) {
        let world_before = self.screen_to_world(anchor_px, viewport_size_px);
        let new_scale = (self.px_per_mm * factor).clamp(Self::MIN_PX_PER_MM, Self::MAX_PX_PER_MM);
        self.px_per_mm = new_scale;
        let world_after = self.screen_to_world(anchor_px, viewport_size_px);
        self.center_mm.x += world_before.x - world_after.x;
        self.center_mm.y += world_before.y - world_after.y;
    }

    /// Fit a world rectangle (mm) comfortably inside the viewport with a padding ratio (e.g. 0.12).
    pub fn fit_rect(&mut self, rect_mm: Rect, viewport_size_px: Vec2, padding_px: f64) {
        let avail_w = (viewport_size_px.x - padding_px * 2.0).max(16.0);
        let avail_h = (viewport_size_px.y - padding_px * 2.0).max(16.0);
        let w = rect_mm.width().max(1.0);
        let h = rect_mm.height().max(1.0);
        let scale = (avail_w / w).min(avail_h / h);
        self.px_per_mm = scale.clamp(Self::MIN_PX_PER_MM, Self::MAX_PX_PER_MM);
        self.center_mm = rect_mm.center();
    }

    /// Zoom percentage assuming 96 DPI = 100% (3.779527559 px/mm).
    pub fn zoom_percent(&self) -> f64 {
        let px_per_mm_100 = 96.0 / 25.4;
        (self.px_per_mm / px_per_mm_100) * 100.0
    }

    pub fn set_zoom_percent(&mut self, percent: f64) {
        let px_per_mm_100 = 96.0 / 25.4;
        let target = (percent / 100.0) * px_per_mm_100;
        self.px_per_mm = target.clamp(Self::MIN_PX_PER_MM, Self::MAX_PX_PER_MM);
    }

    /// Visible world rectangle in mm.
    pub fn visible_world_rect(&self, viewport_size_px: Vec2) -> Rect {
        let p0 = self.screen_to_world(Point::ZERO, viewport_size_px);
        let p1 = self.screen_to_world(
            Point::new(viewport_size_px.x, viewport_size_px.y),
            viewport_size_px,
        );
        Rect::from_points(p0, p1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_at_keeps_anchor_point_fixed() {
        let mut cam = Camera::default();
        let vp = Vec2::new(1280.0, 720.0);
        let cursor = Point::new(412.0, 295.0);

        let before = cam.screen_to_world(cursor, vp);
        cam.zoom_at(1.75, cursor, vp);
        let after = cam.screen_to_world(cursor, vp);

        assert!((before.x - after.x).abs() < 1e-9);
        assert!((before.y - after.y).abs() < 1e-9);
    }

    #[test]
    fn world_screen_round_trip() {
        let cam = Camera::default();
        let vp = Vec2::new(1920.0, 1080.0);
        let world = Point::new(123.45, 67.89);
        let screen = cam.world_to_screen(world, vp);
        let back = cam.screen_to_world(screen, vp);
        assert!((back.x - world.x).abs() < 1e-9);
        assert!((back.y - world.y).abs() < 1e-9);
    }
}
