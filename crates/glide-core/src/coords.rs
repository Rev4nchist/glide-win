use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rect(pub i32, pub i32, pub i32, pub i32);
impl Rect {
    pub fn center(self) -> (i32, i32) {
        (self.0 + self.2 / 2, self.1 + self.3 / 2)
    }
    pub fn contains(self, (x, y): (i32, i32)) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
    pub fn absolute(self, p: (i32, i32)) -> Option<(i32, i32)> {
        if !self.contains(p) {
            return None;
        }
        let map = |i: i32, n: i32| (((2 * i as i64 + 1) * 32768 / n as i64).min(65535)) as i32;
        Some((map(p.0 - self.0, self.2), map(p.1 - self.1, self.3)))
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Canvas {
    pub screen: Rect,
    pub width: i32,
    pub height: i32,
}
impl Canvas {
    pub fn fit(screen: Rect, edge: i32) -> Self {
        let scale = (edge as f64 / screen.2.max(screen.3).max(1) as f64).min(1.);
        Self {
            screen,
            width: (screen.2 as f64 * scale).round().max(1.) as i32,
            height: (screen.3 as f64 * scale).round().max(1.) as i32,
        }
    }
    pub fn physical(self, x: i32, y: i32) -> Option<(i32, i32)> {
        let Rect(l, t, w, h) = self.screen;
        if !Rect(0, 0, self.width, self.height).contains((x, y)) {
            return None;
        }
        Some((
            l + ((x as f64 + 0.5) * w as f64 / self.width as f64).floor() as i32,
            t + ((y as f64 + 0.5) * h as f64 / self.height as f64).floor() as i32,
        ))
    }
    pub fn project(self, (x, y): (i32, i32)) -> (i32, i32) {
        let Rect(l, t, w, h) = self.screen;
        (
            ((x - l) as f64 * self.width as f64 / w as f64).floor() as i32,
            ((y - t) as f64 * self.height as f64 / h as f64).floor() as i32,
        )
    }
}
#[test]
fn offsets() {
    for edge in [1024, 1280, 1568] {
        let c = Canvas::fit(Rect(-2560, -400, 2560, 1440), edge);
        for xy in [(0, 0), (edge - 1, c.height - 1), (12, 45)] {
            let p = c.physical(xy.0, xy.1).unwrap();
            assert_eq!(c.project(p), xy);
            assert!(Rect(-2560, -400, 4480, 1480).absolute(p).is_some());
        }
        assert_eq!(c.physical(edge, 0), None);
    }
}
