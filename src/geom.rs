pub type P = [f32; 2];

pub fn homog(d: &[P; 4], s: &[P; 4]) -> Option<[f64; 8]> {
    let mut a = [[0f64; 9]; 8];
    for i in 0..4 {
        let (x, y) = (d[i][0] as f64, d[i][1] as f64);
        let (u, v) = (s[i][0] as f64, s[i][1] as f64);
        a[2 * i] = [x, y, 1., 0., 0., 0., -u * x, -u * y, u];
        a[2 * i + 1] = [0., 0., 0., x, y, 1., -v * x, -v * y, v];
    }
    for c in 0..8 {
        let mut p = c;
        for r in c + 1..8 {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        if a[p][c].abs() < 1e-10 {
            return None;
        }
        a.swap(c, p);
        let pv = a[c];
        for r in 0..8 {
            if r != c {
                let f = a[r][c] / pv[c];
                for k in c..9 {
                    a[r][k] -= f * pv[k];
                }
            }
        }
    }
    let mut h = [0f64; 8];
    for i in 0..8 {
        h[i] = a[i][8] / a[i][i];
    }
    Some(h)
}

pub fn apply(h: &[f64; 8], x: f64, y: f64) -> (f64, f64) {
    let w = h[6] * x + h[7] * y + 1.;
    ((h[0] * x + h[1] * y + h[2]) / w, (h[3] * x + h[4] * y + h[5]) / w)
}

pub fn dist(a: P, b: P) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn bbox(p: &[P]) -> (f32, f32, f32, f32) {
    p.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |m, q| {
        (m.0.min(q[0]), m.1.min(q[1]), m.2.max(q[0]), m.3.max(q[1]))
    })
}

pub fn inside(p: &[P], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn ident() {
        let q = [[0., 0.], [10., 0.], [10., 10.], [0., 10.]];
        let h = homog(&q, &q).unwrap();
        let (x, y) = apply(&h, 3., 7.);
        assert!((x - 3.).abs() < 1e-6 && (y - 7.).abs() < 1e-6);
    }

    #[test]
    fn persp() {
        let d = [[0., 0.], [100., 0.], [100., 50.], [0., 50.]];
        let s = [[10., 10.], [90., 20.], [80., 70.], [5., 60.]];
        let h = homog(&d, &s).unwrap();
        for i in 0..4 {
            let (x, y) = apply(&h, d[i][0] as f64, d[i][1] as f64);
            assert!((x - s[i][0] as f64).abs() < 1e-6 && (y - s[i][1] as f64).abs() < 1e-6);
        }
    }

    #[test]
    fn hit() {
        let p = [[0., 0.], [10., 0.], [10., 10.], [0., 10.]];
        assert!(inside(&p, 5., 5.) && !inside(&p, 15., 5.));
    }
}

pub fn ell_pts(p: &[P], n: usize) -> Vec<P> {
    let (x0, y0, x1, y1) = bbox(p);
    let (cx, cy, rx, ry) = ((x0 + x1) / 2., (y0 + y1) / 2., (x1 - x0) / 2., (y1 - y0) / 2.);
    (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

pub fn ell_h(p: &[P]) -> Vec<P> {
    let m = |a: P, b: P| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    vec![p[0], p[1], p[2], p[3], m(p[0], p[1]), m(p[1], p[2]), m(p[2], p[3]), m(p[3], p[0])]
}

pub fn ell_in(p: &[P], x: f32, y: f32) -> bool {
    let (x0, y0, x1, y1) = bbox(p);
    let (cx, cy, rx, ry) = ((x0 + x1) / 2., (y0 + y1) / 2., (x1 - x0) / 2., (y1 - y0) / 2.);
    rx > 0. && ry > 0. && ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.
}

#[cfg(test)]
mod t2 {
    use super::*;

    #[test]
    fn ell() {
        let p = [[0., 0.], [10., 0.], [10., 6.], [0., 6.]];
        assert!(ell_in(&p, 5., 3.) && !ell_in(&p, 0.5, 0.5));
        assert_eq!(ell_h(&p).len(), 8);
        assert_eq!(ell_pts(&p, 12).len(), 12);
    }
}
