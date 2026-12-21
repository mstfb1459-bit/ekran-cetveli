//! Hesaplar: ölçü, birim, kenar bulma ve renk. Windows'a dokunmaz, bu yüzden tek başına denenir.

use corseus_ortak::{dil::iki, ikif};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Birim {
    Px,
    Cm,
    Inc,
}

impl Birim {
    pub const HEPSI: [Birim; 3] = [Birim::Px, Birim::Cm, Birim::Inc];

    pub fn ad(self) -> &'static str {
        match self {
            Birim::Px => "px",
            Birim::Cm => "cm",
            Birim::Inc => iki("inç", "in"),
        }
    }

    pub fn no(self) -> u8 {
        self as u8
    }

    pub fn coz(n: u8) -> Birim {
        Self::HEPSI[(n as usize).min(2)]
    }

    pub fn sonraki(self) -> Birim {
        Self::HEPSI[(self as usize + 1) % 3]
    }

    /// Bir birim kaç piksel eder.
    pub fn piksel(self, px_mm: f32) -> f32 {
        match self {
            Birim::Px => 1.0,
            Birim::Cm => px_mm * 10.0,
            Birim::Inc => px_mm * 25.4,
        }
    }

    /// Piksel sayısını bu birimde yazar (birim adı olmadan).
    pub fn yaz(self, px: f32, px_mm: f32) -> String {
        match self {
            Birim::Px => format!("{}", px.round() as i64),
            _ => ondalik(px / self.piksel(px_mm), 2),
        }
    }
}

/// Dile göre virgüllü ya da noktalı sayı.
pub fn ondalik(x: f32, basamak: usize) -> String {
    let s = format!("{x:.basamak$}");
    if corseus_ortak::dil::ingilizce() { s } else { s.replace('.', ",") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sekil {
    /// Seçilen alanın eni ve boyu (uçtaki pikseller dâhil).
    Kutu,
    /// Uçlar arası yatay ve dikey fark.
    Cizgi,
}

/// Geçmişte duran ölçü. Piksel olarak saklanır; birim değişince yeniden yazılır.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Olcu {
    pub sekil: Sekil,
    pub x: i32,
    pub y: i32,
    pub px_mm: f32,
}

impl Olcu {
    pub fn kutu(en: i32, boy: i32, px_mm: f32) -> Olcu {
        Olcu { sekil: Sekil::Kutu, x: en, y: boy, px_mm }
    }

    pub fn cizgi(dx: i32, dy: i32, px_mm: f32) -> Olcu {
        Olcu { sekil: Sekil::Cizgi, x: dx, y: dy, px_mm }
    }

    /// Uçtaki pikseller de sayılır: düz çizgi, aynı genişlikteki kutuyla aynı sayıyı verir.
    pub fn uzunluk(&self) -> f32 {
        match self.sekil {
            Sekil::Kutu => (self.x as f32).hypot(self.y as f32),
            Sekil::Cizgi => (self.x as f32).hypot(self.y as f32) + 1.0,
        }
    }

    /// Yatay çizgi 0, dik çizgi 90 derece; çizginin hangi yöne çekildiği fark etmez.
    pub fn aci(&self) -> f32 {
        if self.x == 0 && self.y == 0 {
            return 0.0;
        }
        (self.y.abs() as f32).atan2(self.x.abs() as f32).to_degrees()
    }

    pub fn metin(&self, b: Birim) -> String {
        match self.sekil {
            Sekil::Kutu => format!("{} × {} {}", b.yaz(self.x as f32, self.px_mm), b.yaz(self.y as f32, self.px_mm), b.ad()),
            Sekil::Cizgi => format!("{} {}", b.yaz(self.uzunluk(), self.px_mm), b.ad()),
        }
    }

    /// Küçük yazıyla verilen ek bilgi.
    pub fn alt(&self, b: Birim) -> String {
        let px = if b == Birim::Px { String::new() } else { format!("{}  ·  ", self.metin(Birim::Px)) };
        match self.sekil {
            Sekil::Kutu => {
                let c = format!("{} {}", b.yaz(self.uzunluk(), self.px_mm), b.ad());
                px + &ikif!("oran {}  ·  köşegen {c}", "ratio {}  ·  diagonal {c}", oran(self.x, self.y))
            }
            Sekil::Cizgi => {
                let (x, y) = (b.yaz(self.x.abs() as f32 + 1.0, self.px_mm), b.yaz(self.y.abs() as f32 + 1.0, self.px_mm));
                px + &ikif!("açı {}°  ·  yatay {x}  ·  dikey {y}", "angle {}°  ·  across {x}  ·  down {y}", ondalik(self.aci(), 1))
            }
        }
    }

    pub fn satir(&self) -> String {
        let s = if self.sekil == Sekil::Kutu { 'k' } else { 'c' };
        format!("{s} {} {} {:.4}", self.x, self.y, self.px_mm)
    }

    pub fn oku(s: &str) -> Option<Olcu> {
        let p: Vec<&str> = s.split_whitespace().collect();
        let [t, x, y, m] = p[..] else { return None };
        let sekil = match t {
            "k" => Sekil::Kutu,
            "c" => Sekil::Cizgi,
            _ => return None,
        };
        let px_mm: f32 = m.parse().ok()?;
        (px_mm.is_finite() && px_mm > 0.1).then_some(Olcu { sekil, x: x.parse().ok()?, y: y.parse().ok()?, px_mm })
    }
}

/// 1920 × 1080 için 16:9; sade değilse 1,37:1 gibi.
pub fn oran(en: i32, boy: i32) -> String {
    let (mut a, mut b) = (en.max(1), boy.max(1));
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let (x, y) = (en.max(1) / a, boy.max(1) / a);
    if x <= 32 && y <= 32 { format!("{x}:{y}") } else { format!("{}:1", ondalik(en.max(1) as f32 / boy.max(1) as f32, 2)) }
}

/// Yarı açık dikdörtgen: `x1` ve `y1` dışarıda kalır.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Alan {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Alan {
    pub fn yeni(x0: i32, y0: i32, x1: i32, y1: i32) -> Alan {
        Alan { x0, y0, x1, y1 }
    }
    /// İki köşe pikselini de içine alan kutu.
    pub fn koseler(a: (i32, i32), b: (i32, i32)) -> Alan {
        Alan { x0: a.0.min(b.0), y0: a.1.min(b.1), x1: a.0.max(b.0) + 1, y1: a.1.max(b.1) + 1 }
    }
    pub fn en(&self) -> i32 {
        self.x1 - self.x0
    }
    pub fn boy(&self) -> i32 {
        self.y1 - self.y0
    }
    pub fn icinde(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x0 && p.0 < self.x1 && p.1 >= self.y0 && p.1 < self.y1
    }
}

fn fark(a: u32, b: u32) -> u32 {
    let k = |s: u32| ((a >> s) & 255).abs_diff((b >> s) & 255);
    k(0).max(k(8)).max(k(16))
}

/// Noktadan dört yöne yürür, renk `tol`dan fazla değişince durur: imlecin altındaki parçanın kutusu.
pub fn kenar_bul(resim: &[u32], satir_en: i32, sinir: Alan, p: (i32, i32), tol: u32) -> Alan {
    let al = |x: i32, y: i32| resim[(y * satir_en + x) as usize];
    let t = al(p.0, p.1);
    let git = |mut n: i32, adim: i32, son: i32, al: &dyn Fn(i32) -> u32| {
        while n != son && fark(al(n + adim), t) <= tol {
            n += adim;
        }
        n
    };
    let yatay = |x: i32| al(x, p.1);
    let dikey = |y: i32| al(p.0, y);
    Alan {
        x0: git(p.0, -1, sinir.x0, &yatay),
        x1: git(p.0, 1, sinir.x1 - 1, &yatay) + 1,
        y0: git(p.1, -1, sinir.y0, &dikey),
        y1: git(p.1, 1, sinir.y1 - 1, &dikey) + 1,
    }
}

/// Shift basılıyken: kutuda kare, çizgide 45 derecenin katı.
pub fn hizala(sekil: Sekil, a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let isaret = |n: i32| if n < 0 { -1 } else { 1 };
    let u = dx.abs().max(dy.abs());
    let kare = (a.0 + u * isaret(dx), a.1 + u * isaret(dy));
    if sekil == Sekil::Kutu {
        return kare;
    }
    let egim = (dy.abs() as f32).atan2(dx.abs() as f32).to_degrees();
    if egim < 22.5 {
        (b.0, a.1)
    } else if egim > 67.5 {
        (a.0, b.1)
    } else {
        kare
    }
}

// ---- Renk ----

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bicim {
    Hex,
    Rgb,
    Hsl,
    Hsv,
}

impl Bicim {
    pub const HEPSI: [Bicim; 4] = [Bicim::Hex, Bicim::Rgb, Bicim::Hsl, Bicim::Hsv];

    pub fn ad(self) -> &'static str {
        match self {
            Bicim::Hex => "HEX",
            Bicim::Rgb => "RGB",
            Bicim::Hsl => "HSL",
            Bicim::Hsv => "HSV",
        }
    }

    pub fn coz(n: u8) -> Bicim {
        Self::HEPSI[(n as usize).min(3)]
    }

    pub fn yaz(self, c: u32) -> String {
        let (r, g, b) = rgb(c);
        match self {
            Bicim::Hex => format!("#{:06X}", c & 0xFF_FFFF),
            Bicim::Rgb => format!("rgb({r}, {g}, {b})"),
            Bicim::Hsl => {
                let (h, s, l) = hsl(c);
                format!("hsl({}, {}%, {}%)", h.round() as i32 % 360, (s * 100.0).round(), (l * 100.0).round())
            }
            Bicim::Hsv => {
                let (h, s, v) = hsv(c);
                format!("hsv({}, {}%, {}%)", h.round() as i32 % 360, (s * 100.0).round(), (v * 100.0).round())
            }
        }
    }
}

pub fn rgb(c: u32) -> (u8, u8, u8) {
    ((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn ton(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (u, a) = (r.max(g).max(b), r.min(g).min(b));
    let d = u - a;
    let h = if d <= 0.0 {
        0.0
    } else if u == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if u == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, u, a)
}

fn oranli(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = rgb(c);
    (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub fn hsl(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = oranli(c);
    let (h, u, a) = ton(r, g, b);
    let l = (u + a) / 2.0;
    let s = if u == a { 0.0 } else { (u - a) / (1.0 - (2.0 * l - 1.0).abs()) };
    (h, s, l)
}

pub fn hsv(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = oranli(c);
    let (h, u, a) = ton(r, g, b);
    (h, if u == 0.0 { 0.0 } else { (u - a) / u }, u)
}

pub fn hsl_rgb(h: f32, s: f32, l: f32) -> u32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let k = |v: f32| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u32;
    k(r) << 16 | k(g) << 8 | k(b)
}

/// Aynı rengin koyudan açığa yedi tonu.
pub fn tonlar(c: u32) -> [u32; 7] {
    let (h, s, _) = hsl(c);
    [0.12, 0.25, 0.38, 0.51, 0.64, 0.77, 0.90].map(|l| hsl_rgb(h, s, l))
}

fn parlaklik(c: u32) -> f32 {
    let (r, g, b) = oranli(c);
    let k = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * k(r) + 0.7152 * k(g) + 0.0722 * k(b)
}

/// WCAG karşıtlık oranı: 1 (aynı) ile 21 (siyah beyaz) arası.
pub fn karsitlik(a: u32, b: u32) -> f32 {
    let (x, y) = (parlaklik(a), parlaklik(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Göze göre renk uzaklığı (CIE Lab).
fn lab(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = oranli(c);
    let k = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let (r, g, b) = (k(r), k(g), k(b));
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    (116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z))
}

const ADLAR: [(u32, &str, &str); 48] = [
    (0x000000, "Siyah", "Black"),
    (0x2B2B2B, "Kömür", "Charcoal"),
    (0x5A5A5A, "Koyu gri", "Dark gray"),
    (0x8C8C8C, "Gri", "Gray"),
    (0xC8C8C8, "Açık gri", "Light gray"),
    (0xFFFFFF, "Beyaz", "White"),
    (0xF5EBDC, "Krem", "Cream"),
    (0xD8C3A5, "Bej", "Beige"),
    (0xE02020, "Kırmızı", "Red"),
    (0x8B1A1A, "Bordo", "Maroon"),
    (0xFA8072, "Somon", "Salmon"),
    (0xF08020, "Turuncu", "Orange"),
    (0xD9531E, "Koyu turuncu", "Dark orange"),
    (0xFFC48A, "Şeftali", "Peach"),
    (0xB87333, "Bakır", "Copper"),
    (0x7A4A24, "Kahverengi", "Brown"),
    (0x3A2114, "Koyu kahverengi", "Dark brown"),
    (0xFFE119, "Sarı", "Yellow"),
    (0xFFF3A0, "Açık sarı", "Light yellow"),
    (0xC9A227, "Altın", "Gold"),
    (0x7A7A20, "Haki", "Olive"),
    (0x22A83A, "Yeşil", "Green"),
    (0x14532D, "Koyu yeşil", "Dark green"),
    (0xA0E8A0, "Açık yeşil", "Light green"),
    (0xA6E22E, "Fıstık yeşili", "Lime"),
    (0x18A0A0, "Turkuaz", "Teal"),
    (0x40E0E8, "Camgöbeği", "Cyan"),
    (0x8CC8FF, "Açık mavi", "Light blue"),
    (0x1E6FE0, "Mavi", "Blue"),
    (0x10205A, "Lacivert", "Navy"),
    (0x7A30C0, "Mor", "Purple"),
    (0x4B2A7A, "Koyu mor", "Dark purple"),
    (0xC8A8F0, "Lila", "Lilac"),
    (0xE040B0, "Fuşya", "Magenta"),
    (0xFFB0C8, "Pembe", "Pink"),
    // Tam doygun ana renkler: Lab uzayında komşularından uzakta kalıyorlar.
    (0xFF0000, "Kırmızı", "Red"),
    (0x0000FF, "Mavi", "Blue"),
    (0x00FF00, "Yeşil", "Green"),
    (0xFFFF00, "Sarı", "Yellow"),
    (0x00FFFF, "Camgöbeği", "Cyan"),
    (0xFF00FF, "Fuşya", "Magenta"),
    // Koyu ve doygun maviler Lab uzayında mora yakın düşer.
    (0x123ABC, "Mavi", "Blue"),
    (0x2030D8, "Mavi", "Blue"),
    (0x000080, "Lacivert", "Navy"),
    (0x102890, "Lacivert", "Navy"),
    (0x6A1CDC, "Mor", "Purple"),
    (0x8000FF, "Mor", "Purple"),
    (0x800080, "Mor", "Purple"),
];

/// En yakın gündelik renk adı.
pub fn renk_adi(c: u32) -> &'static str {
    let (l, a, b) = lab(c);
    let en = ADLAR
        .iter()
        .min_by(|x, y| {
            let u = |r: u32| {
                let (l2, a2, b2) = lab(r);
                (l - l2).powi(2) + (a - a2).powi(2) + (b - b2).powi(2)
            };
            u(x.0).total_cmp(&u(y.0))
        })
        .unwrap_or(&ADLAR[0]);
    iki(en.1, en.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kenar_kutuyu_tam_bulur() {
        // 40 × 30 zemin, içinde 12 × 7 kutu.
        let (en, boy) = (40, 30);
        let mut r = vec![0x101010u32; en * boy];
        for y in 10..17 {
            for x in 5..17 {
                r[y * en + x] = 0xFF8800;
            }
        }
        let s = Alan::yeni(0, 0, 40, 30);
        assert_eq!(kenar_bul(&r, 40, s, (9, 12), 16), Alan::yeni(5, 10, 17, 17));
        // Zeminden bakınca satır ekranın ucuna, sütun kutunun üstüne kadar gider.
        assert_eq!(kenar_bul(&r, 40, s, (9, 2), 16), Alan::yeni(0, 0, 40, 10));
        // Köşede taşma yok.
        assert_eq!(kenar_bul(&r, 40, s, (39, 29), 16), Alan::yeni(0, 0, 40, 30));
        // Hoşgörü yüksekse kenar görülmez.
        assert_eq!(kenar_bul(&r, 40, s, (9, 12), 255), s);
        // Sınır dışına çıkılmaz (ikinci ekran).
        assert_eq!(kenar_bul(&r, 40, Alan::yeni(20, 0, 40, 30), (30, 5), 16), Alan::yeni(20, 0, 40, 30));
    }

    #[test]
    fn olcu_yazilari() {
        corseus_ortak::dil::sec(false);
        let o = Olcu::kutu(640, 360, 4.0);
        assert_eq!(o.metin(Birim::Px), "640 × 360 px");
        assert_eq!(o.metin(Birim::Cm), "16,00 × 9,00 cm");
        assert_eq!(oran(1920, 1080), "16:9");
        assert_eq!(oran(1, 1), "1:1");
        assert_eq!(oran(1366, 768), "1,78:1");
        let c = Olcu::cizgi(99, 0, 4.0);
        assert_eq!(c.metin(Birim::Px), "100 px");
        assert_eq!(c.aci(), 0.0);
        assert_eq!(Olcu::cizgi(-50, 0, 4.0).aci(), 0.0);
        assert_eq!(Olcu::cizgi(0, 50, 4.0).aci(), 90.0);
        assert!((Olcu::cizgi(50, -50, 4.0).aci() - 45.0).abs() < 0.01);
        assert!((Olcu::cizgi(50, 50, 4.0).aci() - 45.0).abs() < 0.01);
        assert_eq!(Olcu::cizgi(0, 0, 4.0).metin(Birim::Px), "1 px");
        assert!((Birim::Inc.piksel(4.0) - 101.6).abs() < 0.001);
    }

    #[test]
    fn olcu_gidis_donus() {
        for o in [Olcu::kutu(3, 4, 3.78), Olcu::cizgi(-7, 12, 5.5)] {
            assert_eq!(Olcu::oku(&o.satir()), Some(o));
        }
        for s in ["", "k 1 2", "x 1 2 3", "k a 2 3", "k 1 2 0", "k 1 2 NaN"] {
            assert_eq!(Olcu::oku(s), None, "{s}");
        }
    }

    #[test]
    fn renk_cevirileri() {
        assert_eq!(Bicim::Hex.yaz(0xFF8800), "#FF8800");
        assert_eq!(Bicim::Hex.yaz(0x00000A), "#00000A");
        assert_eq!(Bicim::Rgb.yaz(0xFF8800), "rgb(255, 136, 0)");
        assert_eq!(Bicim::Hsl.yaz(0xFF8800), "hsl(32, 100%, 50%)");
        assert_eq!(Bicim::Hsv.yaz(0x336699), "hsv(210, 67%, 60%)");
        assert_eq!(Bicim::Hsl.yaz(0xFFFFFF), "hsl(0, 0%, 100%)");
        // Kırmızıya çok yakın ton 360 değil 0 yazmalı.
        assert_eq!(Bicim::Hsl.yaz(0xFF0001), "hsl(0, 100%, 50%)");
        for c in [0x000000, 0xFFFFFF, 0xFF8800, 0x123456, 0x80FF01, 0x7F7F80, 0xC01BEE] {
            let (h, s, l) = hsl(c);
            assert_eq!(hsl_rgb(h, s, l), c, "{c:06X}");
        }
    }

    #[test]
    fn karsitlik_ve_adlar() {
        corseus_ortak::dil::sec(false);
        assert!((karsitlik(0, 0xFFFFFF) - 21.0).abs() < 0.01);
        assert!((karsitlik(0x336699, 0x336699) - 1.0).abs() < 0.001);
        for (c, ad) in [(0xFF0000, "Kırmızı"), (0x0000FF, "Mavi"), (0xFFFF00, "Sarı"), (0xFEFEFE, "Beyaz"), (0x00AA22, "Yeşil"), (0x808080, "Gri"), (0x123ABC, "Mavi"), (0x1A2F9E, "Lacivert"), (0x000070, "Lacivert"), (0x7020E0, "Mor"), (0x3355EE, "Mavi"), (0xD9531E, "Koyu turuncu"), (0xE8301C, "Kırmızı"), (0xF97316, "Turuncu")] {
            assert_eq!(renk_adi(c), ad, "{c:06X}");
        }
    }

    #[test]
    fn shift_hizasi() {
        assert_eq!(hizala(Sekil::Kutu, (10, 10), (50, 20)), (50, 50));
        assert_eq!(hizala(Sekil::Kutu, (10, 10), (0, 5)), (0, 0));
        assert_eq!(hizala(Sekil::Cizgi, (0, 0), (100, 9)), (100, 0));
        assert_eq!(hizala(Sekil::Cizgi, (0, 0), (9, -100)), (0, -100));
        assert_eq!(hizala(Sekil::Cizgi, (0, 0), (100, 80)), (100, 100));
    }
}
