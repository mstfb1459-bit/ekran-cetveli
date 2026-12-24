//! Corseus masaüstü uygulamalarının ortak parçaları: labirent küp simgesi,
//! seçilebilir renkler, düğmeler, açılış/kapanış, Windows tepsisi, ses ve pencere işleri.
pub mod dil;
pub mod kup;
pub mod ses;
pub mod tema;
pub mod tepsi;
pub mod ton;
pub mod win;

pub use eframe;
pub use eframe::egui;