//! What is rendered off the main thread and then drawn as an image: bounded in time and in
//! memory, and kept while it fits.

// Geometry in floats.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Bounds, Corners, Global, Pixels, Point, RenderImage, Window, point, px, size};

/// A job still running after this is given up: its source is shown.
const DEADLINE: Duration = Duration::from_secs(3);
/// The pixels kept, four bytes each.
const BUDGET: usize = 12 * 1024 * 1024;
/// The widest and tallest image drawn, in device pixels.
pub(crate) const MAX_SIDE: u32 = 4096;
/// The largest image drawn, in device pixels.
pub(crate) const MAX_PIXELS: u64 = 4 * 1024 * 1024;

/// What a job gives back.
pub(crate) struct Raster {
    /// An image, its colors not premultiplied.
    pub(crate) pixels: image::RgbaImage,
    /// Device pixels per logical pixel.
    pub(crate) scale: f32,
    /// Blank around what is measured, in logical pixels.
    pub(crate) margin: f32,
    /// The height above the baseline, in logical pixels, the margin excluded.
    pub(crate) ascent: f32,
}

/// A rendered image and where it sits.
pub(crate) struct Drawing {
    image: Arc<RenderImage>,
    /// The whole image.
    width: Pixels,
    height: Pixels,
    margin: Pixels,
    ascent: Pixels,
}

impl Drawing {
    fn new(raster: Raster) -> Self {
        let Raster {
            mut pixels,
            scale,
            margin,
            ascent,
        } = raster;
        let (wide, high) = pixels.dimensions();
        // gpui takes blue, green, red.
        for pixel in pixels.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        #[expect(clippy::cast_precision_loss, reason = "at most MAX_SIDE")]
        let logical = |side: u32| px(side as f32 / scale);
        Self {
            image: Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
            width: logical(wide),
            height: logical(high),
            margin: px(margin),
            ascent: px(ascent),
        }
    }

    fn bytes(&self) -> usize {
        self.image.as_bytes(0).map_or(0, <[u8]>::len)
    }

    /// Width, height above the baseline and depth below it, the margin excluded.
    pub(crate) fn extent(&self) -> (Pixels, Pixels, Pixels) {
        let inner = |side: Pixels| (side - self.margin - self.margin).max(px(0.0));
        (
            inner(self.width),
            self.ascent,
            (inner(self.height) - self.ascent).max(px(0.0)),
        )
    }

    /// Draw, `shrunk` times its size, with the left end of the baseline at `origin`.
    pub(crate) fn paint(&self, origin: Point<Pixels>, shrunk: f32, window: &mut Window) {
        let corner = origin - point(self.margin * shrunk, (self.margin + self.ascent) * shrunk);
        let area = Bounds::new(corner, size(self.width * shrunk, self.height * shrunk));
        let image = self.image.clone();
        let painted = window.paint_image(area, area, Corners::default(), image, 0, false);
        if let Err(error) = painted {
            log::warn!("image not drawn: {error}");
        }
    }
}

/// Where a job stands.
#[derive(Clone)]
pub(crate) enum State {
    Pending,
    Ready(Rc<Drawing>),
    Failed,
}

#[derive(Default)]
struct Cache {
    entries: BTreeMap<String, (u64, State)>,
    used: u64,
}

impl Global for Cache {}

impl Cache {
    /// Drop what was used longest ago until the pixels fit.
    fn trim(&mut self) {
        let size = |state: &State| match state {
            State::Ready(drawing) => drawing.bytes(),
            State::Pending | State::Failed => 256,
        };
        let mut total: usize = self.entries.values().map(|(_, s)| size(s)).sum();
        while total > BUDGET && self.entries.len() > 1 {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, (used, _))| *used)
                .map(|(key, _)| key.clone());
            let Some(entry) = oldest.and_then(|key| self.entries.remove(&key)) else {
                break;
            };
            total = total.saturating_sub(size(&entry.1));
        }
    }

    fn put(&mut self, key: String, state: State) {
        self.used = self.used.wrapping_add(1);
        self.entries.insert(key, (self.used, state));
        self.trim();
    }
}

/// The state of the drawing named `key`, which `job` renders in the background the first time.
/// The windows are drawn again when it is done.
pub(crate) fn request(
    key: String,
    job: impl FnOnce() -> Option<Raster> + Send + 'static,
    cx: &mut App,
) -> State {
    let cache = cx.default_global::<Cache>();
    cache.used = cache.used.wrapping_add(1);
    let now = cache.used;
    if let Some((used, state)) = cache.entries.get_mut(&key) {
        *used = now;
        return state.clone();
    }
    cache.put(key.clone(), State::Pending);

    let rendered = cx.background_executor().spawn(async move { job() });
    let named = key.clone();
    cx.spawn(async move |app| {
        let raster = rendered.await;
        app.update(|app| {
            let state = raster.map_or(State::Failed, |r| State::Ready(Rc::new(Drawing::new(r))));
            app.default_global::<Cache>().put(named, state);
            app.refresh_windows();
        });
    })
    .detach();
    cx.spawn(async move |app| {
        app.background_executor().timer(DEADLINE).await;
        app.update(|app| {
            let late = app.default_global::<Cache>();
            if matches!(late.entries.get(&key), Some((_, State::Pending))) {
                late.put(key, State::Failed);
            }
        });
    })
    .detach();
    State::Pending
}
