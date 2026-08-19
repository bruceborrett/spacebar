use crate::models::{Clip, ClipTransform, Project, TrackType, TransitionType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl CanvasBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height * 4) as usize;
        // Default to solid opaque black (#06070a, alpha 255)
        let mut rgba = vec![0u8; size];
        for i in (0..size).step_by(4) {
            rgba[i] = 6;
            rgba[i + 1] = 7;
            rgba[i + 2] = 10;
            rgba[i + 3] = 255;
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    pub fn new_transparent(width: u32, height: u32) -> Self {
        let size = (width * height * 4) as usize;
        Self {
            width,
            height,
            rgba: vec![0u8; size],
        }
    }

    pub fn clear(&mut self, r: u8, g: u8, b: u8, a: u8) {
        for i in (0..self.rgba.len()).step_by(4) {
            self.rgba[i] = r;
            self.rgba[i + 1] = g;
            self.rgba[i + 2] = b;
            self.rgba[i + 3] = a;
        }
    }

    #[inline(always)]
    pub fn get_pixel(&self, x: u32, y: u32) -> (u8, u8, u8, u8) {
        if x >= self.width || y >= self.height {
            return (0, 0, 0, 0);
        }
        let idx = ((y * self.width + x) * 4) as usize;
        (
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        )
    }

    #[inline(always)]
    pub fn set_pixel(&mut self, x: u32, y: u32, r: u8, g: u8, b: u8, a: u8) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y * self.width + x) * 4) as usize;
        self.rgba[idx] = r;
        self.rgba[idx + 1] = g;
        self.rgba[idx + 2] = b;
        self.rgba[idx + 3] = a;
    }

    /// Blends a source pixel with Porter-Duff Source-Over compositing.
    #[inline(always)]
    pub fn blend_pixel(&mut self, x: u32, y: u32, src_r: u8, src_g: u8, src_b: u8, src_a: u8) {
        if src_a == 0 || x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y * self.width + x) * 4) as usize;
        if src_a == 255 {
            self.rgba[idx] = src_r;
            self.rgba[idx + 1] = src_g;
            self.rgba[idx + 2] = src_b;
            self.rgba[idx + 3] = 255;
            return;
        }

        let sa = src_a as f32 / 255.0;
        let da = self.rgba[idx + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);

        if out_a > 0.0 {
            let sr = src_r as f32;
            let sg = src_g as f32;
            let sb = src_b as f32;
            let dr = self.rgba[idx] as f32;
            let dg = self.rgba[idx + 1] as f32;
            let db = self.rgba[idx + 2] as f32;

            let out_r = ((sr * sa + dr * da * (1.0 - sa)) / out_a).round() as u8;
            let out_g = ((sg * sa + dg * da * (1.0 - sa)) / out_a).round() as u8;
            let out_b = ((sb * sa + db * da * (1.0 - sa)) / out_a).round() as u8;

            self.rgba[idx] = out_r;
            self.rgba[idx + 1] = out_g;
            self.rgba[idx + 2] = out_b;
            self.rgba[idx + 3] = (out_a * 255.0).round() as u8;
        }
    }
}

pub struct Compositor;

impl Compositor {
    /// Applies affine transformation, opacity, transitions, and alpha blends a source image onto a canvas buffer.
    pub fn render_clip_layer(
        canvas: &mut CanvasBuffer,
        source_rgba: &[u8],
        source_w: u32,
        source_h: u32,
        transform: &ClipTransform,
        clip: &Clip,
        current_frame: i64,
    ) {
        if source_w == 0 || source_h == 0 || source_rgba.is_empty() {
            return;
        }

        let base_opacity = transform.opacity.clamp(0.0, 1.0);
        if base_opacity <= 0.0 {
            return;
        }

        // Calculate transition modifier
        let (transition_opacity_mul, dip_black_factor, dip_white_factor, wipe_crop, slide_offset_x) =
            Self::calculate_transition_state(clip, current_frame, canvas.width as f32);

        let final_opacity = (base_opacity * transition_opacity_mul).clamp(0.0, 1.0);
        if final_opacity <= 0.0 {
            return;
        }

        let scale_x = if transform.scale_x.abs() < 0.001 { 0.001 } else { transform.scale_x };
        let scale_y = if transform.scale_y.abs() < 0.001 { 0.001 } else { transform.scale_y };

        let rad = transform.rotation.to_radians();
        let cos_r = rad.cos();
        let sin_r = rad.sin();

        let dst_w = canvas.width as f32;
        let dst_h = canvas.height as f32;
        let src_w = source_w as f32;
        let src_h = source_h as f32;

        // Clip centers
        let src_cx = src_w / 2.0;
        let src_cy = src_h / 2.0;
        let dst_cx = dst_w / 2.0 + transform.x + slide_offset_x;
        let dst_cy = dst_h / 2.0 + transform.y;

        // Bounding box on target canvas
        let (min_x, max_x, min_y, max_y) = Self::compute_projected_bounds(
            src_w, src_h, src_cx, src_cy, dst_cx, dst_cy, scale_x, scale_y, cos_r, sin_r, dst_w, dst_h,
        );

        // Inverse transformation parameters
        let inv_scale_x = 1.0 / scale_x;
        let inv_scale_y = 1.0 / scale_y;

        for dy in min_y..=max_y {
            for dx in min_x..=max_x {
                let px = dx as f32;
                let py = dy as f32;

                // Relative to target center
                let rel_x = px - dst_cx;
                let rel_y = py - dst_cy;

                // Rotate backwards by -rad
                let unrot_x = rel_x * cos_r + rel_y * sin_r;
                let unrot_y = -rel_x * sin_r + rel_y * cos_r;

                // Scale backwards
                let unscaled_x = unrot_x * inv_scale_x;
                let unscaled_y = unrot_y * inv_scale_y;

                // Source pixel coordinate
                let sx = unscaled_x + src_cx;
                let sy = unscaled_y + src_cy;

                if sx >= 0.0 && sx < (src_w - 1.0) && sy >= 0.0 && sy < (src_h - 1.0) {
                    // Check wipe crop if active
                    if let Some((min_wipe, max_wipe)) = wipe_crop {
                        let norm_x = sx / src_w;
                        if norm_x < min_wipe || norm_x > max_wipe {
                            continue;
                        }
                    }

                    // Bilinear sampling
                    let x0 = sx.floor() as u32;
                    let y0 = sy.floor() as u32;
                    let x1 = (x0 + 1).min(source_w - 1);
                    let y1 = (y0 + 1).min(source_h - 1);

                    let fx = sx - sx.floor();
                    let fy = sy - sy.floor();

                    let w00 = (1.0 - fx) * (1.0 - fy);
                    let w10 = fx * (1.0 - fy);
                    let w01 = (1.0 - fx) * fy;
                    let w11 = fx * fy;

                    let idx00 = ((y0 * source_w + x0) * 4) as usize;
                    let idx10 = ((y0 * source_w + x1) * 4) as usize;
                    let idx01 = ((y1 * source_w + x0) * 4) as usize;
                    let idx11 = ((y1 * source_w + x1) * 4) as usize;

                    let mut r = (source_rgba[idx00] as f32 * w00
                        + source_rgba[idx10] as f32 * w10
                        + source_rgba[idx01] as f32 * w01
                        + source_rgba[idx11] as f32 * w11)
                        .round();

                    let mut g = (source_rgba[idx00 + 1] as f32 * w00
                        + source_rgba[idx10 + 1] as f32 * w10
                        + source_rgba[idx01 + 1] as f32 * w01
                        + source_rgba[idx11 + 1] as f32 * w11)
                        .round();

                    let mut b = (source_rgba[idx00 + 2] as f32 * w00
                        + source_rgba[idx10 + 2] as f32 * w10
                        + source_rgba[idx01 + 2] as f32 * w01
                        + source_rgba[idx11 + 2] as f32 * w11)
                        .round();

                    let src_a = (source_rgba[idx00 + 3] as f32 * w00
                        + source_rgba[idx10 + 3] as f32 * w10
                        + source_rgba[idx01 + 3] as f32 * w01
                        + source_rgba[idx11 + 3] as f32 * w11)
                        .round();

                    // Apply dip to black
                    if dip_black_factor < 1.0 {
                        r *= dip_black_factor;
                        g *= dip_black_factor;
                        b *= dip_black_factor;
                    }

                    // Apply dip to white
                    if dip_white_factor > 0.0 {
                        r = r * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                        g = g * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                        b = b * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                    }

                    let a = ((src_a * final_opacity).round() as u8).min(255);
                    canvas.blend_pixel(dx, dy, r as u8, g as u8, b as u8, a);
                } else if sx >= -0.5 && sx < src_w && sy >= -0.5 && sy < src_h {
                    // Nearest fallback at edges
                    let x0 = sx.round().clamp(0.0, src_w - 1.0) as u32;
                    let y0 = sy.round().clamp(0.0, src_h - 1.0) as u32;
                    let idx = ((y0 * source_w + x0) * 4) as usize;

                    let mut r = source_rgba[idx] as f32;
                    let mut g = source_rgba[idx + 1] as f32;
                    let mut b = source_rgba[idx + 2] as f32;
                    let src_a = source_rgba[idx + 3] as f32;

                    if dip_black_factor < 1.0 {
                        r *= dip_black_factor;
                        g *= dip_black_factor;
                        b *= dip_black_factor;
                    }
                    if dip_white_factor > 0.0 {
                        r = r * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                        g = g * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                        b = b * (1.0 - dip_white_factor) + 255.0 * dip_white_factor;
                    }

                    let a = ((src_a * final_opacity).round() as u8).min(255);
                    canvas.blend_pixel(dx, dy, r as u8, g as u8, b as u8, a);
                }
            }
        }
    }

    /// Computes transition factors: (opacity_multiplier, dip_black_factor, dip_white_factor, wipe_crop, slide_offset_x)
    fn calculate_transition_state(
        clip: &Clip,
        current_frame: i64,
        canvas_width: f32,
    ) -> (f32, f32, f32, Option<(f32, f32)>, f32) {
        let mut opacity_mul = 1.0f32;
        let mut dip_black = 1.0f32;
        let mut dip_white = 0.0f32;
        let mut wipe_crop = None;
        let mut slide_offset_x = 0.0f32;

        let clip_offset = current_frame - clip.start_in_timeline;
        let clip_end_offset = (clip.start_in_timeline + clip.duration) - current_frame;

        // Transition IN
        if let Some(trans_in) = &clip.transition_in {
            if trans_in.duration_frames > 0 && clip_offset < trans_in.duration_frames {
                let t = (clip_offset as f32 / trans_in.duration_frames as f32).clamp(0.0, 1.0);
                match trans_in.transition_type {
                    TransitionType::CrossDissolve => {
                        opacity_mul *= t;
                    }
                    TransitionType::DipToBlack => {
                        dip_black *= t;
                    }
                    TransitionType::DipToWhite => {
                        dip_white = (1.0 - t).max(dip_white);
                    }
                    TransitionType::WipeLeft => {
                        // Reveal from right to left
                        wipe_crop = Some((1.0 - t, 1.0));
                    }
                    TransitionType::WipeRight => {
                        // Reveal from left to right
                        wipe_crop = Some((0.0, t));
                    }
                    TransitionType::SlideLeft => {
                        slide_offset_x += (1.0 - t) * canvas_width;
                    }
                    TransitionType::SlideRight => {
                        slide_offset_x -= (1.0 - t) * canvas_width;
                    }
                }
            }
        }

        // Transition OUT
        if let Some(trans_out) = &clip.transition_out {
            if trans_out.duration_frames > 0 && clip_end_offset <= trans_out.duration_frames {
                let t = (clip_end_offset as f32 / trans_out.duration_frames as f32).clamp(0.0, 1.0);
                match trans_out.transition_type {
                    TransitionType::CrossDissolve => {
                        opacity_mul *= t;
                    }
                    TransitionType::DipToBlack => {
                        dip_black *= t;
                    }
                    TransitionType::DipToWhite => {
                        dip_white = (1.0 - t).max(dip_white);
                    }
                    TransitionType::WipeLeft => {
                        wipe_crop = Some((0.0, t));
                    }
                    TransitionType::WipeRight => {
                        wipe_crop = Some((1.0 - t, 1.0));
                    }
                    TransitionType::SlideLeft => {
                        slide_offset_x -= (1.0 - t) * canvas_width;
                    }
                    TransitionType::SlideRight => {
                        slide_offset_x += (1.0 - t) * canvas_width;
                    }
                }
            }
        }

        (opacity_mul, dip_black, dip_white, wipe_crop, slide_offset_x)
    }

    fn compute_projected_bounds(
        src_w: f32,
        src_h: f32,
        src_cx: f32,
        src_cy: f32,
        dst_cx: f32,
        dst_cy: f32,
        scale_x: f32,
        scale_y: f32,
        cos_r: f32,
        sin_r: f32,
        dst_w: f32,
        dst_h: f32,
    ) -> (u32, u32, u32, u32) {
        // 4 corners of the source clip relative to its center
        let corners = [
            (-src_cx, -src_cy),
            (src_w - src_cx, -src_cy),
            (src_w - src_cx, src_h - src_cy),
            (-src_cx, src_h - src_cy),
        ];

        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;

        for (cx, cy) in corners {
            let sx = cx * scale_x;
            let sy = cy * scale_y;
            let rot_x = sx * cos_r - sy * sin_r + dst_cx;
            let rot_y = sx * sin_r + sy * cos_r + dst_cy;

            if rot_x < min_x { min_x = rot_x; }
            if rot_x > max_x { max_x = rot_x; }
            if rot_y < min_y { min_y = rot_y; }
            if rot_y > max_y { max_y = rot_y; }
        }

        let clamped_min_x = min_x.floor().clamp(0.0, dst_w - 1.0) as u32;
        let clamped_max_x = max_x.ceil().clamp(0.0, dst_w - 1.0) as u32;
        let clamped_min_y = min_y.floor().clamp(0.0, dst_h - 1.0) as u32;
        let clamped_max_y = max_y.ceil().clamp(0.0, dst_h - 1.0) as u32;

        (clamped_min_x, clamped_max_x, clamped_min_y, clamped_max_y)
    }

    /// Iterates through video tracks from bottom (V1) to top (V2, V3...) and composites active clips.
    pub fn composite_project_frame<F>(
        project: &Project,
        current_frame: i64,
        target_width: u32,
        target_height: u32,
        mut decode_frame: F,
    ) -> Result<CanvasBuffer, String>
    where
        F: FnMut(&Clip, u32, u32) -> Result<Option<Vec<u8>>, String>,
    {
        let mut canvas = CanvasBuffer::new(target_width, target_height);

        let any_video_solo = project
            .tracks
            .iter()
            .any(|t| t.track_type == TrackType::Video && t.solo);

        // Process video tracks in ascending order (V1 at bottom, V2 on top)
        for track in &project.tracks {
            if track.track_type != TrackType::Video {
                continue;
            }
            if any_video_solo && !track.solo {
                continue;
            }
            if track.muted {
                continue;
            }

            for clip in &track.clips {
                if current_frame >= clip.start_in_timeline
                    && current_frame < clip.start_in_timeline + clip.duration
                {
                    if let Some(frame_bytes) = decode_frame(clip, target_width, target_height)? {
                        Self::render_clip_layer(
                            &mut canvas,
                            &frame_bytes,
                            target_width,
                            target_height,
                            &clip.transform,
                            clip,
                            current_frame,
                        );
                    }
                }
            }
        }

        Ok(canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Transition;

    #[test]
    fn test_canvas_buffer_creation_and_pixel_access() {
        let mut canvas = CanvasBuffer::new(100, 100);
        assert_eq!(canvas.width, 100);
        assert_eq!(canvas.height, 100);
        assert_eq!(canvas.rgba.len(), 100 * 100 * 4);

        let (r, g, b, a) = canvas.get_pixel(10, 10);
        assert_eq!(r, 6);
        assert_eq!(g, 7);
        assert_eq!(b, 10);
        assert_eq!(a, 255);

        canvas.set_pixel(10, 10, 255, 0, 128, 255);
        let (r, g, b, a) = canvas.get_pixel(10, 10);
        assert_eq!((r, g, b, a), (255, 0, 128, 255));
    }

    #[test]
    fn test_alpha_compositing_layering() {
        let mut canvas = CanvasBuffer::new(10, 10);
        // Base red color
        canvas.set_pixel(5, 5, 200, 0, 0, 255);

        // Blend 50% opacity green over red
        canvas.blend_pixel(5, 5, 0, 200, 0, 128);
        let (r, g, b, a) = canvas.get_pixel(5, 5);
        assert_eq!(a, 255);
        // Blended color should be approx (100, 100, 0)
        assert!(r > 80 && r < 120, "r was {}", r);
        assert!(g > 80 && g < 120, "g was {}", g);
        assert_eq!(b, 0);
    }

    #[test]
    fn test_transform_position_and_scale_compositing() {
        let mut canvas = CanvasBuffer::new(200, 200);

        // Source 100x100 solid red
        let src_rgba = vec![255, 0, 0, 255].repeat(100 * 100);
        let clip = Clip::new("c1".into(), "a1".into(), "Test".into(), 0, 100);

        let transform = ClipTransform {
            x: 50.0,
            y: 50.0,
            scale_x: 0.5,
            scale_y: 0.5,
            rotation: 0.0,
            opacity: 1.0,
        };

        Compositor::render_clip_layer(&mut canvas, &src_rgba, 100, 100, &transform, &clip, 0);

        // Center should be red (canvas center 100 + 50 = 150)
        let (r, g, b, _) = canvas.get_pixel(150, 150);
        assert_eq!(r, 255);
        assert_eq!(g, 0);
        assert_eq!(b, 0);

        // Outside transformed bounds should remain background
        let (r, g, b, _) = canvas.get_pixel(10, 10);
        assert_eq!(r, 6);
        assert_eq!(g, 7);
        assert_eq!(b, 10);
    }

    #[test]
    fn test_cross_dissolve_transition() {
        let mut canvas = CanvasBuffer::new(50, 50);
        let src_rgba = vec![255, 255, 255, 255].repeat(50 * 50);

        let mut clip = Clip::new("c1".into(), "a1".into(), "Test".into(), 0, 100);
        clip.transition_in = Some(Transition {
            transition_type: TransitionType::CrossDissolve,
            duration_frames: 20,
        });

        // At frame 0 (progress 0%), opacity multiplier is 0 -> canvas stays black
        Compositor::render_clip_layer(&mut canvas, &src_rgba, 50, 50, &clip.transform, &clip, 0);
        let (r, _, _, _) = canvas.get_pixel(25, 25);
        assert_eq!(r, 6); // Background color

        // At frame 10 (progress 50%), opacity is 0.5 -> intermediate color
        let mut canvas2 = CanvasBuffer::new(50, 50);
        Compositor::render_clip_layer(&mut canvas2, &src_rgba, 50, 50, &clip.transform, &clip, 10);
        let (r, _, _, _) = canvas2.get_pixel(25, 25);
        assert!(r > 100 && r < 160, "Expected blended r, got {}", r);
    }
}
