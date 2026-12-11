use std::collections::HashMap;
use std::io::Cursor;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use anyhow::{Result, ensure};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};

#[derive(Default)]
pub struct Images(HashMap<&'static str, Image>);

enum Image {
    Loading(Receiver<Result<ColorImage>>),
    Ready(TextureHandle),
    Failed,
}

impl Images {
    pub fn texture(
        &mut self,
        ctx: &Context,
        url: &'static str,
        is_map: bool,
    ) -> Option<&TextureHandle> {
        let state = self.0.entry(url).or_insert_with(|| {
            let (send, receive) = mpsc::channel();
            let ctx = ctx.clone();
            let texture_limit = ctx.input(|input| input.max_texture_side).min(4096) as u32;
            let mut request = ehttp::Request::get(url);
            request.timeout = Some(std::time::Duration::from_secs(15));
            ehttp::fetch(request, move |result| {
                let result = result.map_err(anyhow::Error::msg).and_then(|response| {
                    ensure!(response.ok, "HTTP {}", response.status);
                    decode(&response.bytes, texture_limit, is_map)
                });
                let _ = send.send(result);
                ctx.request_repaint();
            });
            Image::Loading(receive)
        });
        if let Image::Loading(receive) = state {
            match receive.try_recv() {
                Ok(Ok(image)) => {
                    *state = Image::Ready(ctx.load_texture(url, image, TextureOptions::LINEAR));
                }
                Ok(Err(_)) | Err(TryRecvError::Disconnected) => *state = Image::Failed,
                Err(TryRecvError::Empty) => (),
            }
        }
        match state {
            Image::Ready(texture) => Some(texture),
            _ => None,
        }
    }

    pub fn failed(&self, url: &str) -> bool {
        matches!(self.0.get(url), Some(Image::Failed))
    }

    pub fn retry(&mut self, url: &str) {
        self.0.remove(url);
    }
}

fn decode(bytes: &[u8], texture_limit: u32, is_map: bool) -> Result<ColorImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let size_limit = if is_map { 8192 } else { 256 };
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(size_limit);
    limits.max_image_height = Some(size_limit);
    reader.limits(limits);
    let mut image = reader.decode()?;
    if is_map {
        ensure!(
            image.width() == 8192 && image.height() == 8192,
            "unexpected map dimensions"
        );
    }
    if image.width().max(image.height()) > texture_limit {
        image = image.thumbnail(texture_limit, texture_limit);
    }
    let image = image.into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}
