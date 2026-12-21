//! Dönen labirent küp: bütün uygulamaların logosu.
//! Çizim matematiği ilk programın `acilis3d.rs` dosyasındaki `kup_ciz`
//! işlevinden uyarlandı; burada ekrana bağlı değil, yalnız çokgen üretir.

use std::sync::OnceLock;

pub type Renk = [u8; 3];

pub const GOLGE: Renk = [58, 22, 8];
pub const BAKIR: Renk = [217, 83, 30];
pub const ACIK: Renk = [242, 140, 56];
pub const PARLAMA: Renk = [255, 208, 160];
const DUVAR_GOLGE: Renk = [0x2E, 0x12, 0x06];
const DUVAR: Renk = [0x6E, 0x2C, 0x12];
const DUVAR_ACIK: Renk = [0x9A, 0x46, 0x1E];

const N: usize = 5;
const ODAK: f32 = 5.0;

pub fn karisim(a: Renk, b: Renk, t: f32) -> Renk {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

#[derive(Clone, Copy)]
struct V(f32, f32, f32);

impl V {
    fn arti(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    fn eksi(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    fn kat(self, s: f32) -> V {
        V(self.0 * s, self.1 * s, self.2 * s)
    }
    fn nokta(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn birim(self) -> V {
        self.kat(1.0 / self.nokta(self).sqrt().max(1e-6))
    }
}

/// Dört köşeli, köşeleri ayrı renkli yüzey. Ressam sırasıyla verilir.
#[derive(Clone, Copy, Debug)]
pub struct Dortgen {
    pub kose: [(f32, f32); 4],
    pub renk: [Renk; 4],
}

#[derive(Clone, Copy)]
struct Labirent {
    sag: [[bool; N]; N],
    alt: [[bool; N]; N],
}

fn labirent_uret(tohum: u64) -> Labirent {
    let mut s = tohum | 1;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let mut l = Labirent { sag: [[true; N]; N], alt: [[true; N]; N] };
    let mut gor = [[false; N]; N];
    gor[0][0] = true;
    let mut yigin = vec![(0usize, 0usize)];
    while let Some(&(x, y)) = yigin.last() {
        let mut kom = Vec::with_capacity(4);
        if x + 1 < N && !gor[y][x + 1] {
            kom.push((x + 1, y));
        }
        if x > 0 && !gor[y][x - 1] {
            kom.push((x - 1, y));
        }
        if y + 1 < N && !gor[y + 1][x] {
            kom.push((x, y + 1));
        }
        if y > 0 && !gor[y - 1][x] {
            kom.push((x, y - 1));
        }
        if kom.is_empty() {
            yigin.pop();
            continue;
        }
        let (nx, ny) = kom[(rnd() % kom.len() as u64) as usize];
        if ny == y {
            l.sag[y][x.min(nx)] = false;
        } else {
            l.alt[y.min(ny)][x] = false;
        }
        gor[ny][nx] = true;
        yigin.push((nx, ny));
    }
    l
}

fn labirentler() -> &'static [Labirent; 6] {
    static L: OnceLock<[Labirent; 6]> = OnceLock::new();
    L.get_or_init(|| {
        let tohum = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9);
        hepsi(tohum)
    })
}

fn hepsi(tohum: u64) -> [Labirent; 6] {
    std::array::from_fn(|i| {
        labirent_uret(
            tohum
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        )
    })
}

/// Küpün görünüm ayarları.
#[derive(Clone, Copy)]
pub struct Kup {
    pub merkez: (f32, f32),
    /// Küpün yarı kenarı, piksel.
    pub yari: f32,
    /// Dönüş saati (saniye).
    pub saat: f32,
    /// Duvarların yükselmesi 0..1 (açılışta büyür).
    pub duvar: f32,
    /// Parlama 0..1 (fare üzerindeyken).
    pub parla: f32,
}

/// Küpü arkadan öne sıralı dörtgenlere çevirir.
pub fn ciz(k: &Kup) -> Vec<Dortgen> {
    ciz_lab(k, labirentler())
}

/// Simge gibi her seferinde aynı çıkması gereken çizimler için.
pub fn ciz_sabit(k: &Kup, tohum: u64) -> Vec<Dortgen> {
    ciz_lab(k, &hepsi(tohum))
}

fn ciz_lab(k: &Kup, lab: &[Labirent; 6]) -> Vec<Dortgen> {
    // Birim küp: yarı kenar 0.5; ekrana `yari / 0.5` ile büyütülür.
    let olcek = k.yari * 2.0;
    let (s1, c1) = (k.saat * 1.1).sin_cos();
    let (s2, c2) = (0.55 + 0.25 * (k.saat * 0.5).sin()).sin_cos();
    let don = |q: V| {
        let q = V(q.0 * c1 + q.2 * s1, q.1, -q.0 * s1 + q.2 * c1);
        V(q.0, q.1 * c2 - q.2 * s2, q.1 * s2 + q.2 * c2)
    };
    let yansit = |q: V| {
        let f = ODAK / (ODAK + q.2) * olcek;
        (k.merkez.0 + q.0 * f, k.merkez.1 + q.1 * f)
    };
    let isik = V(-0.45, -0.65, -1.0).birim();
    let kose: [V; 8] = std::array::from_fn(|i| {
        let s = |b: usize| if i & b != 0 { 0.5 } else { -0.5 };
        don(V(s(1), s(2), s(4)))
    });
    const YUZ: [([f32; 3], [usize; 4]); 6] = [
        ([1.0, 0.0, 0.0], [1, 3, 7, 5]),
        ([-1.0, 0.0, 0.0], [0, 4, 6, 2]),
        ([0.0, 1.0, 0.0], [2, 6, 7, 3]),
        ([0.0, -1.0, 0.0], [0, 1, 5, 4]),
        ([0.0, 0.0, 1.0], [4, 5, 7, 6]),
        ([0.0, 0.0, -1.0], [0, 2, 3, 1]),
    ];
    let kamera = V(0.0, 0.0, -ODAK);
    let mut yuzler: Vec<(f32, usize, V)> = YUZ
        .iter()
        .enumerate()
        .filter_map(|(i, (e, _))| {
            let n = don(V(e[0], e[1], e[2]));
            let orta = n.kat(0.5);
            (n.nokta(orta.eksi(kamera)) < 0.0).then_some((orta.2, i, n))
        })
        .collect();
    yuzler.sort_by(|a, b| b.0.total_cmp(&a.0));

    let hucre_px = olcek / N as f32;
    let duvarli = hucre_px >= 4.0 && k.duvar > 0.01;
    let mut cikti = Vec::with_capacity(if duvarli { 500 } else { 40 });
    for (_, yi, n) in yuzler {
        let idx = YUZ[yi].1;
        let l = n.nokta(isik).max(0.0);
        let c0 = kose[idx[0]];
        let (eu, ev) = (kose[idx[1]].eksi(c0), kose[idx[3]].eksi(c0));
        let nokta = |u: f32, w: f32| c0.arti(eu.kat(u)).arti(ev.kat(w));
        let ton = |u: f32, w: f32| {
            let g = (u + 1.0 - w) * 0.5;
            let t = karisim(BAKIR, ACIK, 0.35 * g + 0.65 * l);
            let c = karisim(GOLGE, t, 0.35 + 0.65 * l * (0.75 + 0.25 * g));
            karisim(c, PARLAMA, 0.35 * k.parla * l * g)
        };
        let alan = |u0: f32, w0: f32, u1: f32, w1: f32| Dortgen {
            kose: [(u0, w0), (u1, w0), (u1, w1), (u0, w1)].map(|(u, w)| yansit(nokta(u, w))),
            renk: [ton(u0, w0), ton(u1, w0), ton(u1, w1), ton(u0, w1)],
        };
        if !duvarli {
            // Küçük boy: koyu çerçeve içinde parlak yüz.
            let koyu = Dortgen { renk: [karisim(GOLGE, DUVAR, 0.4 + 0.6 * l); 4], ..alan(0.0, 0.0, 1.0, 1.0) };
            cikti.push(koyu);
            cikti.push(alan(0.09, 0.09, 0.91, 0.91));
            if hucre_px >= 1.6 {
                // Labirenti andıran tek kıvrım.
                let r = [karisim(DUVAR, DUVAR_ACIK, l); 4];
                for (a, b, c, d) in [(0.3, 0.3, 0.7, 0.4), (0.3, 0.4, 0.4, 0.7), (0.55, 0.55, 0.91, 0.65)] {
                    cikti.push(Dortgen { renk: r, ..alan(a, b, c, d) });
                }
            }
            continue;
        }
        cikti.push(alan(0.0, 0.0, 1.0, 1.0));

        let m = &lab[yi];
        let mut duvarlar: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(48);
        for y in 0..N {
            for x in 0..N {
                if x + 1 < N && m.sag[y][x] {
                    duvarlar.push((x + 1, y, x + 1, y + 1));
                }
                if y + 1 < N && m.alt[y][x] {
                    duvarlar.push((x, y + 1, x + 1, y + 1));
                }
            }
        }
        for i in 0..N {
            duvarlar.push((i, 0, i + 1, 0));
            duvarlar.push((i, N, i + 1, N));
            duvarlar.push((0, i, 0, i + 1));
            duvarlar.push((N, i, N, i + 1));
        }
        let h = 1.0 / N as f32;
        let yuk = n.kat(h * 0.34 * k.duvar);
        let (du, dv) = (eu.kat(h * 0.11), ev.kat(h * 0.11));
        let izg = |u: usize, w: usize| nokta(u as f32 * h, w as f32 * h);
        duvarlar.sort_by(|a, b| {
            let za = izg(a.0, a.1).2 + izg(a.2, a.3).2;
            let zb = izg(b.0, b.1).2 + izg(b.2, b.3).2;
            zb.total_cmp(&za)
        });
        let ust_renk = karisim(
            karisim(DUVAR, DUVAR_ACIK, 0.25 + 0.6 * l),
            PARLAMA,
            0.25 * k.parla * l,
        );
        for (x0, y0, x1, y1) in duvarlar {
            let (kal, uz) = if y0 == y1 { (dv, du) } else { (du, dv) };
            let (a, b) = (izg(x0, y0).eksi(uz), izg(x1, y1).arti(uz));
            let taban = [a.eksi(kal), b.eksi(kal), b.arti(kal), a.arti(kal)];
            let ust = taban.map(|q| q.arti(yuk));
            for (dis, i0, i1) in [(kal.kat(-1.0), 0, 1), (kal, 2, 3), (uz.kat(-1.0), 3, 0), (uz, 1, 2)] {
                if dis.nokta(taban[i0].eksi(kamera)) >= 0.0 {
                    continue;
                }
                let ls = dis.birim().nokta(isik).max(0.0);
                cikti.push(Dortgen {
                    kose: [taban[i0], taban[i1], ust[i1], ust[i0]].map(yansit),
                    renk: [karisim(DUVAR_GOLGE, DUVAR, 0.30 + 0.55 * ls); 4],
                });
            }
            cikti.push(Dortgen { kose: ust.map(yansit), renk: [ust_renk; 4] });
        }
    }
    cikti
}

/// Program simgesi: saydam zeminde küp, kare RGBA. Kenarlar 4x4 örnekle yumuşar.
pub fn simge(boy: usize) -> Vec<u8> {
    const O: usize = 4;
    let g = boy * O;
    let k = Kup {
        merkez: (g as f32 * 0.5, g as f32 * 0.5),
        yari: g as f32 * 0.285,
        saat: 0.62,
        duvar: 1.0,
        parla: 0.35,
    };
    // Küçük simgede labirent çamura döner; sade yüz kullanılır.
    let k = if boy < 40 { Kup { duvar: 0.0, ..k } } else { k };
    let mut tuval = vec![[0u8; 4]; g * g];
    for d in ciz_sabit(&k, 7) {
        for uc in [[0, 1, 2], [0, 2, 3]] {
            let p = uc.map(|i| d.kose[i]);
            let alan = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
            if alan.abs() < 1e-3 {
                continue;
            }
            let sinir = |f: fn(f32, f32) -> f32, s: fn(&(f32, f32)) -> f32| {
                f(f(s(&p[0]), s(&p[1])), s(&p[2])).clamp(0.0, g as f32 - 1.0) as usize
            };
            for y in sinir(f32::min, |q| q.1)..=sinir(f32::max, |q| q.1) {
                for x in sinir(f32::min, |q| q.0)..=sinir(f32::max, |q| q.0) {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let a = |u: (f32, f32), w: (f32, f32)| {
                        ((w.0 - u.0) * (py - u.1) - (px - u.0) * (w.1 - u.1)) / alan
                    };
                    let (w0, w1, w2) = (a(p[1], p[2]), a(p[2], p[0]), a(p[0], p[1]));
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let r: [f32; 3] = std::array::from_fn(|i| {
                        d.renk[uc[0]][i] as f32 * w0 + d.renk[uc[1]][i] as f32 * w1 + d.renk[uc[2]][i] as f32 * w2
                    });
                    tuval[y * g + x] = [r[0] as u8, r[1] as u8, r[2] as u8, 255];
                }
            }
        }
    }
    let mut cikti = Vec::with_capacity(boy * boy * 4);
    for y in 0..boy {
        for x in 0..boy {
            let (mut t, mut a) = ([0u32; 3], 0u32);
            for j in 0..O {
                for i in 0..O {
                    let q = tuval[(y * O + j) * g + x * O + i];
                    if q[3] > 0 {
                        a += 1;
                        for c in 0..3 {
                            t[c] += q[c] as u32;
                        }
                    }
                }
            }
            for c in t {
                cikti.push(c.checked_div(a).unwrap_or(0) as u8);
            }
            cikti.push((a * 255 / (O * O) as u32) as u8);
        }
    }
    cikti
}

/// Çok boylu .ico dosyası (32 bit, sıkıştırmasız).
pub fn ico() -> Vec<u8> {
    let boylar = [16usize, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut bas = vec![0u8, 0, 1, 0, boylar.len() as u8, 0];
    let mut govde: Vec<u8> = Vec::new();
    for b in boylar {
        let px = simge(b);
        let maske = b.div_ceil(32) * 4 * b;
        let uzun = 40 + b * b * 4 + maske;
        let kenar = if b == 256 { 0 } else { b as u8 };
        bas.extend([kenar, kenar, 0, 0, 1, 0, 32, 0]);
        bas.extend((uzun as u32).to_le_bytes());
        bas.extend(((6 + 16 * boylar.len() + govde.len()) as u32).to_le_bytes());
        govde.extend(40u32.to_le_bytes());
        govde.extend((b as u32).to_le_bytes());
        govde.extend((b as u32 * 2).to_le_bytes());
        govde.extend([1, 0, 32, 0]);
        govde.extend([0u8; 24]);
        for y in (0..b).rev() {
            for x in 0..b {
                let i = (y * b + x) * 4;
                govde.extend([px[i + 2], px[i + 1], px[i], px[i + 3]]);
            }
        }
        govde.extend(std::iter::repeat_n(0u8, maske));
    }
    bas.extend(govde);
    bas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labirent_tam_bagli() {
        for t in 1..50u64 {
            let l = labirent_uret(t * 7919);
            let acik = l.sag.iter().flatten().chain(l.alt.iter().flatten()).filter(|d| !**d).count();
            assert_eq!(acik, N * N - 1);
        }
    }

    #[test]
    fn her_acida_sinirda_kalir() {
        for i in 0..400 {
            let k = Kup { merkez: (100.0, 100.0), yari: 40.0, saat: i as f32 * 0.1, duvar: 1.0, parla: 0.0 };
            let d = ciz(&k);
            assert!(d.len() > 100);
            for (x, y) in d.iter().flat_map(|d| d.kose) {
                assert!((x - 100.0).hypot(y - 100.0) < 40.0 * 2.2);
            }
        }
    }

    #[test]
    fn simge_dolu_ve_kosesi_saydam() {
        for b in [16, 32, 256] {
            let s = simge(b);
            assert_eq!(s.len(), b * b * 4);
            assert_eq!(s[3], 0);
            assert_eq!(s[(b / 2 * b + b / 2) * 4 + 3], 255);
        }
        assert_eq!(&ico()[..4], &[0, 0, 1, 0]);
    }
}