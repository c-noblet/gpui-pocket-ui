//! What is rendered off the main thread and then drawn as an image: bounded in time and in
//! memory, and kept while it fits.

// Geometry in floats.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Bounds, Corners, Global, Pixels, Point, RenderImage, Window, point, px, size};

/// A job still running after this is given up: its source is shown.
const DEADLINE: Duration = Duration::from_secs(3);
/// The pixels kept for later, four bytes each.
const BUDGET: usize = 12 * 1024 * 1024;
/// The pixels of what is on screen at once: past this, the source is shown.
const LIMIT: usize = 96 * 1024 * 1024;
/// The widest and tallest image drawn, in device pixels.
pub(crate) const MAX_SIDE: u32 = 4096;
/// The largest image drawn, in device pixels.
#[cfg(feature = "math")]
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

/// The drawings a view shows now. The cache never drops them: dropping one would have it
/// rendered again at once, without end.
pub(crate) type Held = Rc<RefCell<Vec<Rc<Drawing>>>>;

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

fn weight(state: &State) -> usize {
    match state {
        State::Ready(drawing) => drawing.bytes(),
        State::Pending | State::Failed => 256,
    }
}

impl Cache {
    fn total(&self) -> usize {
        self.entries.values().map(|(_, s)| weight(s)).sum()
    }

    /// Drop what nothing shows, used longest ago first, until the pixels fit.
    fn trim(&mut self) -> Vec<Arc<RenderImage>> {
        let mut total = self.total();
        let mut dropped = Vec::new();
        while total > BUDGET {
            let oldest = self
                .entries
                .iter()
                .filter(|(_, (_, state))| match state {
                    State::Ready(drawing) => Rc::strong_count(drawing) == 1,
                    State::Failed => true,
                    State::Pending => false,
                })
                .min_by_key(|(_, (used, _))| *used)
                .map(|(key, _)| key.clone());
            let Some((_, state)) = oldest.and_then(|key| self.entries.remove(&key)) else {
                break;
            };
            total = total.saturating_sub(weight(&state));
            if let State::Ready(drawing) = state {
                dropped.push(drawing.image.clone());
            }
        }
        dropped
    }

    /// Returns the images to free.
    fn put(&mut self, key: String, state: State) -> Vec<Arc<RenderImage>> {
        self.used = self.used.wrapping_add(1);
        let full = matches!(state, State::Ready(_)) && self.total() + weight(&state) > LIMIT;
        let state = if full { State::Failed } else { state };
        let shown = state.clone();
        self.entries.insert(key, (self.used, state));
        let dropped = self.trim();
        drop(shown);
        dropped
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
    // Not `put`: an image is only freed outside a frame, so nothing is evicted here.
    cache.entries.insert(key.clone(), (now, State::Pending));

    let rendered = cx.background_executor().spawn(async move { job() });
    let named = key.clone();
    cx.spawn(async move |app| {
        let raster = rendered.await;
        app.update(|app| {
            let state = raster.map_or(State::Failed, |r| State::Ready(Rc::new(Drawing::new(r))));
            for image in app.default_global::<Cache>().put(named, state) {
                app.drop_image(image, None);
            }
            app.refresh_windows();
        });
    })
    .detach();
    cx.spawn(async move |app| {
        app.background_executor().timer(DEADLINE).await;
        app.update(|app| {
            let late = app.default_global::<Cache>();
            if matches!(late.entries.get(&key), Some((_, State::Pending))) {
                for image in late.put(key, State::Failed) {
                    app.drop_image(image, None);
                }
            }
        });
    })
    .detach();
    State::Pending
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::{BUDGET, Cache, Drawing, Raster, State};

    fn large() -> Rc<Drawing> {
        // Three of them pass the budget.
        let pixels = image::RgbaImage::new(1024, 1280);
        Rc::new(Drawing::new(Raster {
            pixels,
            scale: 2.0,
            margin: 0.0,
            ascent: 1.0,
        }))
    }

    #[test]
    fn what_is_shown_stays_and_the_rest_leaves_oldest_first() {
        let mut cache = Cache::default();
        let shown = [large(), large(), large()];
        for (name, drawing) in ["a", "b", "c"].into_iter().zip(&shown) {
            assert!(
                cache
                    .put(name.into(), State::Ready(drawing.clone()))
                    .is_empty()
            );
        }
        assert!(cache.total() > BUDGET);

        drop(shown);
        let dropped = cache.put("d".into(), State::Ready(large()));
        assert_eq!(dropped.len(), 2);
        assert!(cache.entries.keys().eq(["c", "d"]));
    }
}
