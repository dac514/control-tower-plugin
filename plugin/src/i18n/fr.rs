//! French. The labels of the faceplate and the names of the presets are in French, with two
//! exceptions that sound system players say in English: the five ways (Sub, Bass, Mid, High and
//! Tweet) and Kill. Base, Mode and Sync are the same word in both languages.
//!
//! A colon has a no-break space before it (`\u{a0}`), as French needs.

use super::{About, Labels, Preset, Strings, Tip, Tips};

pub const STRINGS: Strings = Strings {
    language: "Français",
    labels: Labels {
        ways: ["Sub", "Bass", "Mid", "High", "Tweet"],
        kill: "Kill",
        growl: "Grain",
        sweep: "Balayage",
        echo: "Écho",
        send: "Envoi",
        repeat: "Répétition",
        echo_time: "Temps d’écho",
        fast: "Rapide",
        slow: "Lent",
        erase: "Effacer",
        level: "Niveau",
        crash: "Fracas",
        base: "Base",
        mode: "Mode",
        beat: "Rythme",
        siren: "Sirène",
        drum: "Tambour",
        off: "Arrêt",
        drive: "Saturation",
        lo_cut: "Coupe-bas",
        hi_cut: "Coupe-haut",
        sync: "Sync",
        tape_loop: "Boucle",
        reverse: "Inverse",
        preset: "Réglage",
    },
    tips: Tips {
        ways: Tip {
            name: "{way}",
            text: "Une partie du son, du grave à l’aigu. Montez-la ou baissez-la. Les repères \
                   autour montrent son niveau.",
        },
        kill: Tip {
            name: "Kill {way}",
            text: "Cliquez pour couper cette partie. Cliquez encore pour la remettre. Maintenez \
                   pour la couper un instant.",
        },
        growl: Tip { name: "Grain", text: "Ajoute du grain à Sub et Bass." },
        sweep: Tip {
            name: "Balayage",
            text: "Coupe le grave, cran par cran. Tout à gauche, il est à l’arrêt.",
        },
        echo_send: Tip {
            name: "Écho",
            text: "La quantité de musique envoyée dans l’écho quand Envoi est activé.",
        },
        send: Tip {
            name: "Envoi",
            text: "Cliquez pour envoyer la musique dans l’écho. Cliquez encore pour arrêter. \
                   Maintenez pour attraper un seul mot.",
        },
        repeat: Tip {
            name: "Répétition",
            text: "La durée de l’écho. Tout en haut, il s’alimente lui-même.",
        },
        echo_time: Tip {
            name: "Temps d’écho",
            text: "L’écart entre les répétitions. Bougez-le pendant que l’écho sonne pour tordre \
                   le son.",
        },
        echo_note: Tip {
            name: "Temps d’écho",
            text: "La note de l’écart entre les répétitions. T est un triolet. D est une note \
                   pointée.",
        },
        erase: Tip { name: "Effacer", text: "Maintenez pour effacer les répétitions." },
        echo_level: Tip {
            name: "Niveau de l’écho", text: "Le volume de l’écho et du fracas."
        },
        crash: Tip { name: "Fracas", text: "Un coup de réverbération à ressort." },
        base: Tip {
            name: "Base", text: "Une hauteur parmi quatre, pour la sirène et le tambour."
        },
        mode: Tip {
            name: "Mode",
            text: "La forme de la sirène\u{a0}: Hurlement, Pulsation, Deux tons ou Descente.",
        },
        beat: Tip {
            name: "Rythme",
            text: "La vitesse de la sirène. Arrêt tient une seule note et calme le tambour.",
        },
        siren_level: Tip {
            name: "Niveau de la sirène",
            text: "Le volume de la sirène et du tambour.",
        },
        siren_echo: Tip {
            name: "Écho de la sirène",
            text: "La quantité de sirène et de tambour envoyée dans l’écho.",
        },
        siren: Tip { name: "Sirène", text: "Maintenez pour faire sonner la sirène." },
        drum: Tip { name: "Tambour", text: "Cliquez pour un coup. Maintenez pour un roulement." },
        drive: Tip {
            name: "Saturation",
            text: "Pousse le son dans l’écho. L’écho revient plus fort et plus sale.",
        },
        lo_cut: Tip {
            name: "Coupe-bas",
            text: "Coupe le grave de chaque répétition. Montez-le pour un écho dub qui monte.",
        },
        hi_cut: Tip {
            name: "Coupe-haut",
            text: "Coupe l’aigu de chaque répétition. Baissez-le pour un écho sombre.",
        },
        double: Tip {
            name: "\u{d7}2",
            text: "Double le temps d’écho. L’écho devient aussi plus sombre.",
        },
        sync: Tip {
            name: "Sync",
            text: "Cale l’écho sur le tempo. Le curseur choisit alors une note.",
        },
        tape_loop: Tip {
            name: "Boucle",
            text: "Fige l’écho en boucle. Cliquez, ou maintenez. Temps d’écho change la vitesse. \
                   Effacer vide la boucle.",
        },
        reverse: Tip {
            name: "Inverse", text: "Joue l’écho à l’envers. Cliquez, ou maintenez."
        },
        dial: Tip {
            name: "Temps d’écho",
            text: "La ligne rouge est votre temps d’écho. Le rail allumé montre jusqu’où va le \
                   curseur. Un temps rouge veut dire que la note est trop longue\u{a0}: l’écho \
                   s’arrête à 4\u{a0}s. Avec Boucle, le repère rouge pâle montre la longueur de \
                   la bande.",
        },
        tape: "bande",
        turn: "Faites glisser vers le haut pour augmenter. Double-clic pour revenir.",
        slide: "Faites glisser le curseur, ou cliquez sur l’échelle. Double-clic pour revenir.",
        about: "À propos de Control Tower",
    },
    presets: [
        Preset {
            name: "Original",
            hint: "L’écho simple. Chaque répétition est un peu plus sombre.",
        },
        Preset {
            name: "Mince",
            hint: "L’écho dub\u{a0}: chaque répétition perd du grave et semble monter.",
        },
        Preset { name: "Sale", hint: "Fort et sale. L’écho sature franchement." },
        Preset {
            name: "Radio",
            hint: "Une bande étroite, comme un petit haut-parleur. Elle se resserre à chaque \
                   répétition.",
        },
        Preset {
            name: "Claque",
            hint: "Une seule répétition, courte et claire, juste derrière le son.",
        },
        Preset { name: "Sombre", hint: "Long, lent et sourd, avec tout le grave." },
        Preset {
            name: "Triolet",
            hint: "Des répétitions qui roulent contre le temps, un peu minces.",
        },
        Preset {
            name: "Nappe",
            hint: "Répétition est réglée là où l’écho s’alimente lui-même. L’écho s’accroche \
                   et devient une nappe sale.",
        },
    ],
    modes: ["Hurlement", "Pulsation", "Deux tons", "Descente"],
    about: About {
        version: "Version {version}",
        what: "Une console de sound system dub pour votre séquenceur\u{a0}: un préampli avec \
               cinq kills, un écho avec une rangée magnétophone, une sirène, un tambour et un \
               fracas de réverbération à ressort.",
        inspired: "Inspiré de Control Tower, la console de la radio de Talawa.fm.",
        talawa: "Talawa.fm\u{a0}: roots, dub et culture sound system. Les dances et sessions à \
                 venir des sounds du monde entier.",
        visit: "Visiter talawa.fm",
        source: "Code source",
        license: "Logiciel libre, sous licence MIT.",
        language: "Langue",
        close: "Fermer",
    },
};
