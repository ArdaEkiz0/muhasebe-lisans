//! Python ile paylaşılan sabitler — TEK kaynak sözleşmenin bu yüzü.
//!
//! Bir sabiti buradan değiştirmek, Python tarafında da (`lisans.py`,
//! `lisans_cekirdek.py`, worker) aynı anda değişmedikçe YAYINLAMAYI
//! BOZAR; ikisi birlikte hareket eder. Python karşılıkları yorumda, satır
//! numarası yerine ad ile verilir (satır numaraları hızla eskiyordu).
//! v2 (25 Kas 2026): deneme kalktı; `DENEME_GUN` ve `CEVRIMDISI_GUN` yalnız
//! v1 uyumu için duruyor ve 0.2.0'dan beri `#[deprecated]`.

/// ESKİ (v1) deneme süresi, gün. v2'de deneme YOK: `lisans.py`,
/// `lisans_cekirdek.py` ve worker_v2'de karşılığı kalmadı; yalnız eski
/// worker (v1) `DEMO_DAYS` hâlâ 15. Yeni kodda kullanmayın.
#[deprecated(since = "0.2.0", note = "v2'de deneme yok")]
pub const DENEME_GUN: i64 = 15;

/// ESKİ (v1): sunucu hiç görmemiş kurulumun çevrimdışı çalışma hakkı, gün.
/// v2'de `lisans.py`'den kaldırıldı (bilet yoksa kilit). Yeni kodda kullanmayın.
#[deprecated(since = "0.2.0", note = "v2'de bilet yoksa kilit; çevrimdışı hak yok")]
pub const CEVRIMDISI_GUN: i64 = 3;

/// v2 paket biletinin `modul` değeri: bu bilet TÜM modüllerin kapısını açar.
/// `lisans_cekirdek.py` `PAKET`, `lisans_hizli` `bilet_karari`.
pub const PAKET_MODUL: &str = "paket";

/// Satılmış anahtar için bitişten sonraki tolerans, gün. `lisans.py` `GRACE_GUN`.
pub const GRACE_GUN: i64 = 14;

/// Eski (v1) imzalı anahtarda en çok cihaz. `lisans.py` `MAKS_CIHAZ`.
/// v2'de cihaz hakkı anahtar başına sunucuda (worker_v2 `cihaz_hakki`) tutulur.
pub const MAKS_CIHAZ: u32 = 5;

/// Saat sapma toleransı, saniye. `lisans.py` `SAAT_SAPMA_TOLERANS_SN` (30 dk).
pub const SAAT_SAPMA_TOLERANS_SN: i64 = 1800;

/// Satıcı anahtar üretim alfabesi (I, O, 0, 1 yok). `lisans.py` `anahtar_kimlik_uret` (legacy) içindeki alfabe.
/// DOĞRULAMA bunu kontrol ETMEZ (Python da etmez): biçim + imza esastır;
/// alfabe yalnız satıcı araçları içindir.
pub const ANAHTAR_ALFABE: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

// --- Gömülü açık anahtarlar -------------------------------------------------
// Bunlar GİZLİ DEĞİLDİR: zaten her dağıtılan uygulamanın içine gömülüdür.
// Gizli olan yalnız sunucudaki imzalama anahtarıdır ve bu crate'e giremez.

/// KDV satılmış anahtar imzası (v1 anahtarları). `lisans.py` `PUBLIC_KEY_B64`.
pub const KDV_SATIS_ACIK_ANAHTARI: &str = "JvSSAsBFgPbVQpyLhCFV23AzDpRlk3OjVJbttlI209w";

/// Paket yetki/modül bileti imzası (v1 ve v2/worker_v2 biletleri). `lisans.py` `AUTH_PUBLIC_KEY_B64`.
pub const PAKET_YETKI_ACIK_ANAHTARI: &str = "EvVRjtCn4wMDAtp5oxeL3C+SRIgW91J6DLVSclZyJfc=";

/// E-Kesinti lease/manifest imzası. `ekesinti/config.py:14` (LICENSE_PUBLIC_KEY).
pub const EKESINTI_ACIK_ANAHTARI: &str = "GYWjDCKeOqv12vi7KnUVpi_3Nd2IaICdNTeReqQIQGM";

/// Luca Mizan anahtar imzası. `lucamizan/lisans/anahtar.py:30` (ACIK_ANAHTAR_B64).
pub const LMZ_ACIK_ANAHTARI: &str = "b5olvsQ3-tdt95rKw0EH10NDYSaSgD3Num9qcnvOUz8";
