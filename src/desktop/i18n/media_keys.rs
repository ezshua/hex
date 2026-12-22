//! Labs › Media keys: the card that turns the lab on.
//! Kept beside the main table so it stays under the source cap, like
//! `middle_mouse`.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Media keys", ["Klawisze multimedialne", "媒体键", "メディアキー", "Medientasten", "Teclas multimedia", "Медіаклавіші"]),
    ("Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows", ["Używaj klawiszy multimedialnych Odtwórz/Pauza, Następny, Poprzedni i Stop jako skrótów w Windows", "在 Windows 上将播放/暂停、下一首、上一首和停止媒体键用作快捷键", "Windows で再生/一時停止、次へ、前へ、停止のメディアキーをショートカットとして使います", "Verwende die Medientasten Wiedergabe/Pause, Weiter, Zurück und Stopp unter Windows als Tastenkürzel", "Usa las teclas multimedia Reproducir/Pausar, Siguiente, Anterior y Detener como atajos en Windows", "Використовуйте медіаклавіші Відтворення/Пауза, Наступна, Попередня та Стоп як скорочення в Windows"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Media keys", "Touches multimédias"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Utilisez les touches multimédias Lecture/Pause, Suivant, Précédent et Arrêt comme raccourcis sous Windows",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Media keys", "Teclas de mídia"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Use as teclas de mídia Reproduzir/Pausar, Próxima, Anterior e Parar como atalhos no Windows",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Media keys", "Медиаклавиши"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Используйте медиаклавиши Воспроизведение/Пауза, Следующая, Предыдущая и Стоп как сочетания клавиш в Windows",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Media keys", "Médiagombok"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Használja a Lejátszás/Szünet, Következő, Előző és Leállítás médiagombokat billentyűparancsként Windowson",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Media keys", "Medya tuşları"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Oynat/Duraklat, Sonraki, Önceki ve Durdur medya tuşlarını Windows'ta kısayol olarak kullanın",
    ),
];

pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("Media keys", "Tasti multimediali"),
    (
        "Use Play/Pause, Next, Previous, and Stop media keys as shortcuts on Windows",
        "Usa i tasti multimediali Riproduci/Pausa, Successivo, Precedente e Stop come scorciatoie su Windows",
    ),
];
