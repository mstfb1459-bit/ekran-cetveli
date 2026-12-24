#![windows_subsystem = "windows"]

mod cekirdek;
mod cetvel;
mod cizim;
mod ekran;
mod monitor;
mod olcum;
mod secici;

use cekirdek::{gorunen_ad, Cekirdek, Komut, AD};
use corseus_ortak::{
    dil::iki,
    eframe, egui, ikif, kup,
    tepsi::{Olay, Tepsi},
    win,
};
use std::sync::{atomic::Ordering, mpsc::channel};
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

fn main() {
    // Pencere hiç açılmasa da (saatin yanında beklerken) ölçüler gerçek piksel olsun.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    if !win::tek_kopya(AD) {
        return;
    }
    corseus_ortak::ton::kur(&win::veri_klasoru(AD), corseus_ortak::ton::TAKIM);
    let c = Cekirdek::baslat();
    let (ac, bekle) = channel();
    *c.ac.lock().unwrap() = Some(ac);

    let k2 = c.clone();
    let k1 = c.clone();
    let tepsi = Tepsi::kur(
        AD,
        gorunen_ad(),
        Box::new(move || {
            let mut m = vec![(1, ikif!("{} penceresini göster", "Show {}", gorunen_ad())), (0, String::new())];
            let cetvel = k1.cetvel_acik.load(Ordering::Relaxed);
            for (i, k) in Komut::HEPSI.into_iter().enumerate() {
                let ad = match k {
                    Komut::Cetvel if cetvel => iki("Cetveli gizle", "Hide the ruler"),
                    Komut::Cetvel => iki("Cetveli göster", "Show the ruler"),
                    _ => k.ad(),
                };
                m.push((10 + i as u32, ad.into()));
            }
            m.push((0, String::new()));
            m.push((2, iki("Çıkış", "Quit").into()));
            m
        }),
        Box::new(move |o| match o {
            Olay::Menu(2) => {
                let gorunur = k2.pencere.lock().is_ok_and(|p| p.as_ref().is_some_and(|p| win::gorunur(p.tutamac)));
                if gorunur {
                    // Görünen pencere kapanış geçişini yapıp öyle kapanır.
                    k2.cikis.store(true, Ordering::Relaxed);
                    k2.ciz();
                } else {
                    // Simgeyi kaldırma isteği bu iş parçacığına gelir; o yüzden başka yerden bitir.
                    let k = k2.clone();
                    std::thread::spawn(move || k.bitir());
                }
            }
            Olay::Menu(n) if (10..14).contains(&n) => k2.komut(Komut::HEPSI[n as usize - 10], false),
            Olay::OneGel | Olay::Menu(_) => k2.one_getir(),
        }),
    );
    let _ = c.tepsi.set(tepsi);

    // Windows ile başladıysa pencere, gerekene dek hiç kurulmaz; kısayollar yine çalışır.
    if std::env::args().any(|a| a == "--tepside") {
        let _ = bekle.recv();
    }

    let v = egui::ViewportBuilder::default()
        .with_title(gorunen_ad())
        .with_inner_size(ekran::BOY)
        .with_min_inner_size(ekran::EN_AZ)
        .with_drag_and_drop(false)
        .with_icon(egui::IconData { rgba: kup::simge(64), width: 64, height: 64 });
    let k = c.clone();
    let sonuc = eframe::run_native(
        AD,
        eframe::NativeOptions { viewport: v, centered: true, multisampling: 4, ..Default::default() },
        Box::new(move |cc| Ok(Box::new(ekran::Ekran::yeni(cc, k)))),
    );
    if let Err(e) = sonuc {
        win::hata_kutusu(
            gorunen_ad(),
            &ikif!(
                "Pencere açılamadı. Ekran kartı sürücüsü OpenGL desteklemiyor olabilir.\n\n{e}",
                "The window could not open. Your graphics driver may not support OpenGL.\n\n{e}"
            ),
        );
    }
    c.bitir();
}
