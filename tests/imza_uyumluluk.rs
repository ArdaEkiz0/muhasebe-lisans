//! İmza uyumluluk vektörleri — ed25519-dalek 2 → 3 geçişinin (RUSTSEC-2026-0620)
//! doğrulama sonucunu değiştirmediğini kilitler.
//!
//! Beklenen değerler ed25519-dalek **2.2.0** `verify_strict` çıktısıdır (5 Ara
//! 2026). Geçiş sırasında 56.619 vakalık bir fark testinde dalek 2 ile dalek 3
//! her vakada aynı sonucu verdi; buradakiler her türden ilk üç vakadır.
//! Python `cryptography` (OpenSSL) da aynı sonucu verir; tek istisna küçük
//! mertebeli (zayıf) açık anahtarlardır: OpenSSL bazılarını kabul eder, dalek
//! strict her zaman reddeder. Gömülü üretim anahtarları zayıf olmadığından bu
//! fark gerçek biletleri etkilemez ve geçişten önce de vardı.
//!
//! Türler: gecerli = doğru imza; imza/anahtar/mesaj-bit = tek bit bozulmuş;
//! S+L = değiştirilebilir (non-canonical) S; S-ust-bit = S'nin üst bitleri
//! dolu; kucuk-mertebe = 8-torsion A ve R; gecerli-A-kucuk-R = gerçek anahtar,
//! küçük mertebeli R; rastgele = çöp; uretim-anahtari-* = gömülü üretim
//! anahtarına sahte veya yabancı imza.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::Signature;
use muhasebe_lisans::imza::dogrulayici;

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// (tür, açık anahtar, mesaj, imza, dalek 2 sonucu) — hepsi onaltılık.
const VEKTORLER: &[(&str, &str, &str, &str, bool)] = &[
    (
        "S+L",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532cc22f8a3b5e5df3268e61523ae1ae8498b36d388a7739141e6f47bf1592e091f",
        false,
    ),
    (
        "S+L",
        "ea46ca9043e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382965888c386792a35802d6beeeae06d4965ee1a02cfbe9486ce42c88c1a7703b16",
        false,
    ),
    (
        "S+L",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd6b8ba24",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ad09a26ee144b85d2a418afe607b2553fa23ca63437c3e9edaedef70a54556914",
        false,
    ),
    (
        "S-ust-bit",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e09ef",
        false,
    ),
    (
        "S-ust-bit",
        "ea46ca9043e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703be6",
        false,
    ),
    (
        "S-ust-bit",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd6b8ba24",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a545569e4",
        false,
    ),
    (
        "anahtar-bit",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b8f",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e090f",
        false,
    ),
    (
        "anahtar-bit",
        "ea46ca9042e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703b06",
        false,
    ),
    (
        "anahtar-bit",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd2b8ba24",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a54556904",
        false,
    ),
    (
        "gecerli",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e090f",
        true,
    ),
    (
        "gecerli",
        "ea46ca9043e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703b06",
        true,
    ),
    (
        "gecerli",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd6b8ba24",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a54556904",
        true,
    ),
    (
        "gecerli-A-kucuk-R",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "gecerli-A-kucuk-R",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a0000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "gecerli-A-kucuk-R",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "00000000000000000000000000000000000000000000000000000000000000800000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "imza-bit",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f3ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e090f",
        false,
    ),
    (
        "imza-bit",
        "ea46ca9043e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af91c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703b06",
        false,
    ),
    (
        "imza-bit",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd6b8ba24",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc38edd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a54556904",
        false,
    ),
    (
        "kucuk-mertebe",
        "0100000000000000000000000000000000000000000000000000000000000000",
        "",
        "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "kucuk-mertebe",
        "0100000000000000000000000000000000000000000000000000000000000000",
        "62696c6574",
        "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "kucuk-mertebe",
        "0100000000000000000000000000000000000000000000000000000000000000",
        "",
        "01000000000000000000000000000000000000000000000000000000000000000100000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "mesaj-bit",
        "8848f94a264926ce9d71513679c2137ee4a10fa6c0488edffaccae7e5cfc0b87",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5be8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e090f",
        false,
    ),
    (
        "mesaj-bit",
        "ea46ca9043e893e7cba612d1131ed11db9ac9f957410ab8b0b0e59321c8d9df1",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7003b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703b06",
        false,
    ),
    (
        "mesaj-bit",
        "e8d7e93b6d6283e907d0b1cb0423788ec1c8a7b6566f03274e01533bd6b8ba24",
        "3148f330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a54556904",
        false,
    ),
    (
        "rastgele",
        "ca7a5462f6f4573ada5aca57653178c2da92975b22b8435f4f47a5e7e135c9d7",
        "78",
        "c27ea8f25b53372ca65d684f8ebe6d67f6cf3bd755d6e8a05979d9e3fcaf41db7337607d8b6ab4ceff87a313596a108558402bf42a33a1f243862a9c2c714706",
        false,
    ),
    (
        "rastgele",
        "b228ac994ba8a178b0a42dd29ad61b1ff33f45ba13fb3f8e6e01dcac4936611b",
        "78",
        "f4361744c4297d01f1e8aa4cab06ef75eae31aa2b1da0cb8c95f83024f41b2483f195abe03db0f04eca5ba316c8d5b09890eeeb0644d95f3185fb5bb75b42605",
        false,
    ),
    (
        "rastgele",
        "b7236b3adfa83d08fee89f3b87594babd0e3ff30b3e81db553783c97c3e1a9db",
        "78",
        "c178683504b457eb7fc5077f2b893f8d9d9084c4962c19dceea45df1f1438a711d2d9abb11f472dd7c03042424e414925b4c163f21e792c5cea37b21c7e83a0c",
        false,
    ),
    (
        "uretim-anahtari-sahte",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "7b226d6f64756c223a2270616b6574227d",
        "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "uretim-anahtari-sahte",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "7b226d6f64756c223a2270616b6574227d",
        "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a0000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "uretim-anahtari-sahte",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "7b226d6f64756c223a2270616b6574227d",
        "00000000000000000000000000000000000000000000000000000000000000800000000000000000000000000000000000000000000000000000000000000000",
        false,
    ),
    (
        "uretim-anahtari-yabanci-imza",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "ee28da26cfbf18a4cd37ba15c81be309b55db1a5a61cfd479f26c6ee5ba8215e",
        "a6c2019e6c819f62dcb8540f705b262d68e93977027283d284f1ccb881cc4532df4e02479b82cdda91491e80cf2009358b36d388a7739141e6f47bf1592e090f",
        false,
    ),
    (
        "uretim-anahtari-yabanci-imza",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "bf5eab51730e7aa1d1f052fc20c74be4218c58c8d82e7e7ff7002b39f1ef150809d49a",
        "c2ad9a0426e93749a9b1415a539601884af11c61888ac85f903edffe7ff8382978b496db4c2f91002c39c74bd00cf5815ee1a02cfbe9486ce42c88c1a7703b06",
        false,
    ),
    (
        "uretim-anahtari-yabanci-imza",
        "26f49202c04580f6d5429c8b842155db70330e94659373a35496edb65236d3dc",
        "314af330a541317fde0c8d76a4b5c98de751788886b601e6def314707198a4d0d424dc79e76c0191",
        "3276f264644d87ed6f4281d7796cc386dd63f30bec79ebb397544a145b8c887ae3c63091fae7727ace7bb74329b8762aa23ca63437c3e9edaedef70a54556904",
        false,
    ),
];

#[test]
fn imza_dogrulama_dalek2_ile_birebir() {
    let mut kabul = 0;
    for (tur, a, m, s, beklenen) in VEKTORLER {
        let imza = Signature::from_slice(&hex(s)).unwrap();
        let gercek = match dogrulayici(&URL_SAFE_NO_PAD.encode(hex(a))) {
            Ok(k) => k.verify_strict(&hex(m), &imza).is_ok(),
            Err(_) => false,
        };
        assert_eq!(gercek, *beklenen, "tür={tur} a={a} s={s}");
        kabul += gercek as usize;
    }
    // Yalnız "gecerli" vakalar kabul edilmeli.
    let gecerli = VEKTORLER.iter().filter(|v| v.0 == "gecerli").count();
    assert_eq!(kabul, gecerli);
}
