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
            text: "Une des cinq parties du son, de la plus grave à la plus aiguë. Montez-la ou \
                   baissez-la, jusqu’à 12 dB. Les repères autour du bouton montrent le volume de \
                   cette partie.",
        },
        kill: Tip {
            name: "Kill {way}",
            text: "Cliquez pour couper cette partie, cliquez encore pour la remettre. Maintenez \
                   pour ne la couper que pendant l’appui.",
        },
        growl: Tip { name: "Grain", text: "Ajoute du grain à Sub et Bass." },
        sweep: Tip {
            name: "Balayage",
            text: "Coupe le grave cran par cran, de 70 Hz à 7,5 kHz. Tout à gauche, il est à \
                   l’arrêt.",
        },
        echo_send: Tip {
            name: "Écho",
            text: "La quantité de musique envoyée dans l’écho quand Envoi est activé.",
        },
        send: Tip {
            name: "Envoi",
            text: "Cliquez pour envoyer la musique dans l’écho, cliquez encore pour arrêter. \
                   Maintenez pour attraper un seul mot. Les répétitions continuent de sonner.",
        },
        repeat: Tip {
            name: "Répétition",
            text: "La durée de l’écho. Tout en haut, il s’alimente lui-même.",
        },
        echo_time: Tip {
            name: "Temps d’écho",
            text: "L’écart entre les répétitions. Bougez-le pendant que l’écho sonne et la \
                   hauteur du son se tord.",
        },
        echo_note: Tip {
            name: "Temps d’écho",
            text: "La note qui règle l’écart entre les répétitions, de 1/32 à 1/2. T est un \
                   triolet et D une note pointée.",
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
            text: "La vitesse de la sirène\u{a0}: 1, 2 ou 3. Sur Arrêt, elle tient une seule \
                   note (Descente descend une seule fois) et le tambour n’ondule plus.",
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
        drum: Tip {
            name: "Tambour",
            text: "Cliquez pour un coup. Maintenez pour un roulement. Vous pouvez le jouer \
                   par-dessus la sirène.",
        },
        drive: Tip {
            name: "Saturation",
            text: "Pousse le son plus fort dans l’écho, jusqu’à 18 dB. L’écho revient plus fort \
                   et plus sale.",
        },
        lo_cut: Tip {
            name: "Coupe-bas",
            text: "Coupe le grave de chaque répétition. Montez-le pour l’écho dub\u{a0}: chaque \
                   répétition devient plus mince et semble monter.",
        },
        hi_cut: Tip {
            name: "Coupe-haut",
            text: "Coupe l’aigu de chaque répétition. Baissez-le pour un écho sourd qui reste \
                   derrière la musique.",
        },
        double: Tip {
            name: "\u{d7}2",
            text: "Double le temps d’écho, jusqu’à 840 ms. L’écho devient aussi plus sombre.",
        },
        sync: Tip {
            name: "Sync",
            text: "Prend le temps d’écho sur le tempo de l’hôte. Le curseur Temps d’écho \
                   choisit alors une note.",
        },
        tape_loop: Tip {
            name: "Boucle",
            text: "Garde ce qui est dans l’écho, comme une boucle de bande. Cliquez pour \
                   l’activer ou l’arrêter, ou maintenez pour ne boucler que pendant l’appui. \
                   Temps d’écho change la vitesse de la boucle, et Effacer efface la partie qui \
                   joue.",
        },
        reverse: Tip {
            name: "Inverse",
            text: "Joue l’écho à l’envers. Cliquez pour l’activer ou l’arrêter, ou maintenez \
                   pour n’inverser que pendant l’appui.",
        },
        dial: Tip {
            name: "Temps d’écho",
            text: "L’aiguille rouge montre le temps d’écho réel, de 40 ms à 2 s. Les repères du \
                   dessous montrent où le tempo place les notes. La rangée de traits montre le \
                   volume de l’écho.",
        },
        turn: "Faites glisser vers le haut ou la droite pour augmenter. Un double-clic le remet \
               à sa place.",
        slide: "Faites glisser le curseur, ou cliquez sur l’échelle. Un double-clic le remet à \
                sa place.",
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
