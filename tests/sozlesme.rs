//! Sözleşme testleri — altın vektörler CANLI Python tarafından üretildi.
//!
//! v2 vektörleri (`v2_*` testleri): `rust/lisans_hizli` (pyo3, Muhasebe Paketi
//! kaynak deposu, v2 hâli, `main` bf2b79b) derlenip Python 3.13'ten
//! çağrıldı; beklenen değerler o çıktıdır (5 Ara 2026).
//!
//! v1 vektörleri (deneme_karari): v1 `.pyd` çıktısı (21 Kas 2026). v2'de
//! deneme yok; bu testler yalnız miras `deneme_karari`nın davranışını kilitler.
//! Yeniden üretme komutu bu dosyanın sonundaki yorumda.

#![allow(deprecated)]

use muhasebe_lisans::karar::{BiletKarari, DenemeDurumu, bilet_karari, deneme_karari, kilit_metni};

/// `lisans_hizli.bilet_karari` dönüşünü (durum, bitis, kalan) biçimine çevirir;
/// geçersiz bilet Python'daki gibi ("", None, None).
fn py(k: Option<BiletKarari>) -> (String, Option<String>, Option<i64>) {
    match k {
        None => (String::new(), None, None),
        Some(k) => (k.durum.as_str().to_string(), k.bitis, k.kalan_gun),
    }
}

#[test]
fn v2_bilet_karari_altin_vektorleri() {
    // (modul, bilet_modul, hwid, kabul, until, bugun) -> lisans_hizli v2 çıktısı
    type V<'a> = (&'a str, Option<&'a str>, &'a str, &'a [&'a str], &'a str, &'a str, (&'a str, Option<&'a str>, Option<i64>));
    let vektorler: [V; 12] = [
        ("kdv", Some("paket"), "H", &["H"], "2027-01-01", "2026-12-05", ("aktif", Some("2027-01-01"), Some(27))),
        ("mizan", Some("paket"), "H", &["H"], "2027-01-01", "2026-12-05", ("aktif", Some("2027-01-01"), Some(27))),
        ("sgk", Some("paket"), "H", &["H"], "2026-12-05", "2026-12-05", ("aktif", Some("2026-12-05"), Some(0))),
        ("kasa", Some("paket"), "H", &["H"], "2026-11-01", "2026-12-05", ("kilitli", Some("2026-11-01"), Some(-34))),
        ("radar", Some(" PAKET "), "H", &["H"], "2027-06-30 23:59:59", "2026-12-05", ("aktif", Some("2027-06-30"), Some(207))),
        ("kdv", Some("paket"), "H", &["G"], "2027-01-01", "2026-12-05", ("", None, None)),
        ("mizan", Some("kdv"), "H", &["H"], "2027-01-01", "2026-12-05", ("", None, None)),
        ("kasa", Some("kasa"), "H", &["H"], "2027-01-01", "2026-12-05", ("aktif", Some("2027-01-01"), Some(27))),
        ("sgk", None, "H", &["H"], "2027-01-01", "2026-12-05", ("", None, None)),
        ("kdv", None, "H", &["H"], "2027-01-01", "2026-12-05", ("aktif", Some("2027-01-01"), Some(27))),
        ("mizan", Some("paket"), "H", &["G", "H"], "", "2026-12-05", ("aktif", None, None)),
        ("paket", Some("kdv"), "H", &["H"], "2027-01-01", "2026-12-05", ("", None, None)),
    ];
    for (modul, bm, hwid, kabul, until, bugun, (durum, bitis, kalan)) in vektorler {
        let gercek = py(bilet_karari(modul, bm, hwid, kabul, Some(until), bugun).unwrap());
        let beklenen = (durum.to_string(), bitis.map(str::to_string), kalan);
        assert_eq!(gercek, beklenen, "vektör: {modul} {bm:?} {kabul:?} {until:?}");
    }
}

#[test]
fn v2_kilit_metni_altin_vektorleri() {
    let kilit = (
        "Lisans gerekli".to_string(),
        "Bu modül için geçerli bir lisans yok. Satın aldığınız ürün anahtarını girin: muhasebepaketi.com.tr/lisans".to_string(),
    );
    let aktif = ("Aktif".to_string(), "Lisans geçerli.".to_string());
    assert_eq!(kilit_metni("kilitli", "yok", None), kilit);
    assert_eq!(kilit_metni("kilitli", "deneme", Some(3)), kilit);
    assert_eq!(kilit_metni("aktif", "bilet", Some(10)), aktif);
    assert_eq!(kilit_metni("deneme", "deneme", Some(5)), aktif);
}

#[test]
fn deneme_karari_altin_vektorler() {
    // (ilk_deneme, kurulum, bugun, deneme_gun, satir_var, durum, bitis, kalan)
    let vektorler: [(Option<&str>, Option<&str>, &str, i64, bool, &str, Option<&str>, i64); 8] = [
        (None, None, "2026-11-21", 15, false, "baslamamis", None, 15),
        (None, Some("2026-11-21"), "2026-11-21", 15, false, "baslamamis", None, 15),
        (Some("2026-11-18"), Some("2026-11-21"), "2026-11-21", 15, true, "deneme", Some("2026-12-03"), 12),
        (Some("2026-11-21"), Some("2026-11-11"), "2026-11-21", 15, true, "deneme", Some("2026-11-26"), 5),
        (Some("2027-01-01"), None, "2026-11-21", 15, true, "deneme", Some("2026-12-06"), 15),
        (Some("2026-10-01"), Some("2026-10-01"), "2026-11-21", 15, true, "kilitli", Some("2026-10-16"), -36),
        (Some("2026-11-06"), None, "2026-11-21", 15, true, "deneme", Some("2026-11-21"), 0),
        (Some("2026-11-07"), None, "2026-11-21", 15, true, "deneme", Some("2026-11-22"), 1),
    ];
    for (ilk, kur, bugun, gun, satir, durum, bitis, kalan) in vektorler {
        let k = deneme_karari(ilk, kur, bugun, gun, satir).unwrap();
        assert_eq!(k.durum.as_str(), durum, "vektör: {ilk:?} {kur:?} {bugun}");
        assert_eq!(k.bitis.as_deref(), bitis, "vektör bitiş: {ilk:?} {kur:?}");
        assert_eq!(k.kalan_gun, kalan, "vektör kalan: {ilk:?} {kur:?}");
    }
}

#[test]
fn kalan_gun_altin_vektorleri() {
    use muhasebe_lisans::kalan_gun;
    assert_eq!(kalan_gun("2026-12-03", "2026-11-21").unwrap(), 12);
    assert_eq!(kalan_gun("2026-11-21", "2026-11-21").unwrap(), 0);
    assert_eq!(kalan_gun("2026-10-16", "2026-11-21").unwrap(), -36);
    assert_eq!(kalan_gun("", "2026-11-21").unwrap(), 0);
    assert_eq!(kalan_gun("2026-11-21T13:00", "2026-11-21").unwrap(), 0);
}

#[test]
fn bilet_karari_altin_vektorleri() {
    use muhasebe_lisans::karar::bilet_karari;
    // (modul, bilet_modul, hwid, kabul_listesi, until, sonuc-durumu, kalan)
    // None sonuç = geçersiz bilet.
    assert!(
        bilet_karari("kdv", None, "KDV-AA", &["KDV-AA"], Some("2027-01-01"), "2026-11-21")
            .unwrap()
            .is_some()
    );
    assert!(
        bilet_karari("sgk", None, "KDV-AA", &["KDV-AA"], Some("2027-01-01"), "2026-11-21")
            .unwrap()
            .is_none(),
        "modul alanı olmayan eski bilet yalnız kdv'yi açmalı"
    );
    let k = bilet_karari("sgk", Some("sgk"), "H", &["H"], Some("2026-11-01"), "2026-11-21").unwrap();
    let k = k.unwrap();
    assert_eq!(k.durum.as_str(), "kilitli");
    assert_eq!(k.kalan_gun, Some(-20));
    let aktif = bilet_karari("mizan", Some("Mizan"), "H", &["H"], Some("2026-11-21"), "2026-11-21")
        .unwrap()
        .unwrap();
    assert_eq!(aktif.durum.as_str(), "aktif"); // büyük/küçük harf toleransı trim+lower
    assert_eq!(aktif.kalan_gun, Some(0));
}

#[test]
fn deneme_durumu_sozi_metinleri() {
    assert_eq!(DenemeDurumu::Baslamamis.as_str(), "baslamamis");
    assert_eq!(DenemeDurumu::Deneme.as_str(), "deneme");
    assert_eq!(DenemeDurumu::Kilitli.as_str(), "kilitli");
}

// Altın vektörleri yeniden üretmek için (Muhasebe Paketi kökünde):
//   1) `cargo build --release` (rust/lisans_hizli); Windows'ta
//      target\release\lisans_hizli.dll -> "lisans_hizli.pyd", Linux/macOS'ta
//      target/release/liblisans_hizli.so -> "lisans_hizli.so" olarak bir klasöre kopyala;
//   2) o klasör sys.path'teyken:
//      import lisans_hizli as l
//      l.bilet_karari(modul, bilet_modul, hwid, kabul, until, bugun)
//      l.kilit_metni(durum, kaynak, kalan_gun); l.kalan_gun(bitis, bugun)
//      (v1 deneme_karari yalnız v1 .pyd'de vardır; v2'de kaldırıldı.)
//   3) çıktıları yukarıdaki vektörlerle karşılaştır; fark VARSA önce Python
//      testlerine (test_lisans_cekirdek_native.py) bak, sonra burada düzelt.
