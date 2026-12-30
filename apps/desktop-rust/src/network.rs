use iced::Rectangle;

#[derive(Default)]
pub struct Network {
    nodes: Vec<[f32; 3]>,
    extent: [f32; 2],
    last: f32,
    cursor: [f32; 2],
    next: f32,
    sparks: Vec<[f32; 6]>,
    pub pairs: u32,
}

// Reproducible seed for visual comparisons. The simulation follows particle-network.tsx.
fn random(i: usize) -> f32 {
    let x = (i as u32).wrapping_mul(747796405).wrapping_add(2891336453);
    let v = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((v >> 22) ^ v) as f32 / 4294967296.
}
impl Network {
    pub fn update(
        &mut self,
        b: &Rectangle,
        time: f32,
        cursor: [f32; 2],
        fixed: bool,
        out: &mut [[f32; 4]],
    ) {
        let total = (b.width * b.height / 9000.).round().clamp(70., 260.);
        let back = (total * 0.46).round() as usize;
        let mid = back + (total * 0.34).round() as usize;
        let count = mid + (total * 0.20).round() as usize;
        self.pairs = ((count - back) * (count - back)) as u32;
        let extent = [b.width, b.height];
        let reset = self.extent != extent || time < self.last;
        if reset {
            self.extent = extent;
            self.nodes.clear();
            self.sparks.clear();
            self.next = 0.;
            self.cursor = [0.; 2];
            for i in 0..count {
                self.nodes.push([
                    random(i) * b.width,
                    random(i + 243) * b.height,
                    random(i + 550) * std::f32::consts::TAU,
                ]);
            }
        }
        let dt = if reset {
            0.
        } else {
            (time - self.last).clamp(0., 0.05)
        };
        self.last = time;
        if !fixed {
            for (c, x) in self.cursor.iter_mut().zip(cursor) {
                *c += (x - *c) * 0.05;
            }
        }
        for (i, node) in self.nodes.iter_mut().enumerate() {
            let (speed, range, depth) = if i < back {
                (0.02, 0.05, 3.)
            } else if i < mid {
                (0.07, 0.07, 9.)
            } else {
                (0.12, 0.10, 20.)
            };
            let steps = if fixed && reset {
                (time * 60.).clamp(0., 600.) as usize
            } else {
                1
            };
            for j in 0..steps {
                let elapsed = if steps > 1 { j as f32 / 60. } else { time };
                let scale = if steps > 1 { 1. } else { dt * 60. };
                node[2] +=
                    (elapsed * 0.15 + random(i + 878) * std::f32::consts::TAU).sin() * 0.02 * scale;
                let (sin, cos) = node[2].sin_cos();
                let v = (speed + range * random(i + 1200)) * scale;
                for axis in 0..2 {
                    node[axis] += v * [cos, sin][axis];
                    if node[axis] < -20. {
                        node[axis] = extent[axis] + 20.;
                    }
                    if node[axis] > extent[axis] + 20. {
                        node[axis] = -20.;
                    }
                }
            }
            out[i] = [
                node[0] + depth * self.cursor[0],
                node[1] + depth * self.cursor[1],
                0.,
                0.,
            ];
        }
        self.sparks.retain(|s| time - s[4] < s[5]);
        if time >= self.next {
            let seed = (time * 1000.) as usize;
            self.next = time + 0.8 + random(seed) * 1.4;
            for j in 0..6 {
                let pick = |k| {
                    back + ((random(seed + 2 * j + k) * (count - back) as f32) as usize)
                        .min(count - back - 1)
                };
                let a = pick(1);
                let c = pick(2);
                let [x, y, ..] = out[a];
                let [u, v, ..] = out[c];
                if a != c
                    && (x - u).hypot(y - v)
                        < 105. + 30. * (f32::from(a >= mid) + f32::from(c >= mid))
                {
                    self.sparks
                        .push([x, y, u, v, time, 0.7 + random(seed + 20) * 0.5]);
                    break;
                }
            }
        }
        for (dst, &[x, y, u, v, start, duration]) in out[261..].iter_mut().zip(&self.sparks) {
            let t = (time - start) / duration;
            let e = if t < 0.5 {
                2. * t * t
            } else {
                1. - 2. * (1. - t).powi(2)
            };
            *dst = [
                x + (u - x) * e,
                y + (v - y) * e,
                (t * std::f32::consts::PI).sin(),
                0.,
            ];
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_motion() {
        let mut n = Network::default();
        let mut out = [[0.; 4]; 263];
        for w in [400., 900., 1920., 4000.] {
            let b = Rectangle {
                width: w,
                height: 1032.,
                ..Default::default()
            };
            n.update(&b, 5., [0.; 2], true, &mut out);
            let saved = out;
            n.update(&b, 5., [1.; 2], true, &mut out);
            assert_eq!(saved, out);
            n.update(&b, 5.02, [1.; 2], false, &mut out);
            assert_ne!(saved[0], out[0]);
        }
        assert_eq!(n.nodes.len(), 260);
    }
}
