//! English. This is the file to copy for a new language.

use super::{About, Labels, Preset, Strings, Tip, Tips};

pub const STRINGS: Strings = Strings {
    language: "English",
    labels: Labels {
        ways: ["Sub", "Bass", "Mid", "High", "Tweet"],
        kill: "Kill",
        growl: "Growl",
        sweep: "Sweep",
        echo: "Echo",
        send: "Send",
        repeat: "Repeat",
        echo_time: "Echo Time",
        fast: "Fast",
        slow: "Slow",
        erase: "Erase",
        level: "Level",
        crash: "Crash",
        base: "Base",
        mode: "Mode",
        beat: "Beat",
        siren: "Siren",
        drum: "Drum",
        off: "Off",
        drive: "Drive",
        lo_cut: "Lo Cut",
        hi_cut: "Hi Cut",
        sync: "Sync",
        tape_loop: "Loop",
        reverse: "Reverse",
        preset: "Preset",
    },
    tips: Tips {
        ways: Tip {
            name: "{way}",
            text: "One part of the sound, from low to high. Raise or lower it. The ring of marks \
                   shows its level.",
        },
        kill: Tip {
            name: "Kill {way}",
            text: "Tap to mute this part. Tap again to hear it. Hold to mute it for a moment.",
        },
        growl: Tip { name: "Growl", text: "Adds grit to Sub and Bass." },
        sweep: Tip { name: "Sweep", text: "Cuts the bass, step by step. Far left is off." },
        echo_send: Tip {
            name: "Echo",
            text: "How much of the music goes into the echo while Send is on.",
        },
        send: Tip {
            name: "Send",
            text: "Tap to send the music into the echo. Tap again to stop. Hold to catch one \
                   word.",
        },
        repeat: Tip {
            name: "Repeat",
            text: "How long the echo keeps going. At the very top, it feeds itself.",
        },
        echo_time: Tip {
            name: "Echo Time",
            text: "The gap between repeats. Move it while the echo rings to bend the pitch.",
        },
        echo_note: Tip {
            name: "Echo Time",
            text: "The note for the gap between repeats. T is a triplet. D is a dotted note.",
        },
        erase: Tip { name: "Erase", text: "Hold to wipe the repeats." },
        echo_level: Tip { name: "Echo Level", text: "How loud the echo and the crash are." },
        crash: Tip { name: "Crash", text: "One hit of spring reverb." },
        base: Tip { name: "Base", text: "One of four pitches, for the siren and the drum." },
        mode: Tip { name: "Mode", text: "The shape of the siren: Wail, Pulse, Two Tone or Fall." },
        beat: Tip {
            name: "Beat",
            text: "How fast the siren moves. Off holds one note and stops the drum wobble.",
        },
        siren_level: Tip { name: "Siren Level", text: "How loud the siren and the drum are." },
        siren_echo: Tip {
            name: "Siren Echo",
            text: "How much of the siren and the drum goes into the echo.",
        },
        siren: Tip { name: "Siren", text: "Hold to sound the siren." },
        drum: Tip { name: "Drum", text: "Tap for one hit. Hold for a roll." },
        drive: Tip {
            name: "Drive",
            text: "Pushes the sound into the echo. The echo gets louder and dirtier.",
        },
        lo_cut: Tip {
            name: "Lo Cut",
            text: "Cuts the bass of each repeat. Raise it for a dub echo that climbs.",
        },
        hi_cut: Tip {
            name: "Hi Cut",
            text: "Cuts the treble of each repeat. Lower it for a dark echo.",
        },
        double: Tip { name: "\u{d7}2", text: "Doubles the echo time. The echo also gets darker." },
        sync: Tip {
            name: "Sync",
            text: "Locks the echo to the tempo. The fader then picks a note.",
        },
        tape_loop: Tip {
            name: "Loop",
            text: "Freezes the echo into a loop. Tap it, or hold it. Echo Time changes the speed. \
                   Erase wipes the loop.",
        },
        reverse: Tip { name: "Reverse", text: "Plays the echo backwards. Tap it, or hold it." },
        dial: Tip {
            name: "Echo Time",
            text: "The red line is your echo time. The lit rail shows how far the fader goes. A \
                   red time means the note is too long, so the echo stops at 4\u{a0}s. With Loop \
                   on, the faint red mark shows the tape length.",
        },
        tape: "tape",
        turn: "Drag up to raise it. Double-click to reset.",
        slide: "Drag the cap, or click the scale. Double-click to reset.",
        about: "About Control Tower",
    },
    presets: [
        Preset { name: "Original", hint: "The plain echo. Each repeat is a little darker." },
        Preset {
            name: "Thin",
            hint: "The dub echo: every repeat loses more of its low end and climbs.",
        },
        Preset { name: "Grit", hint: "Loud and dirty. The echo hits the clip hard." },
        Preset {
            name: "Radio",
            hint: "A narrow band, like a small speaker. It gets narrower as it repeats.",
        },
        Preset { name: "Slap", hint: "One short, bright repeat close behind the sound." },
        Preset { name: "Dark", hint: "Long, slow and dull, with the low end left in." },
        Preset { name: "Triplet", hint: "Repeats that roll against the beat, a little thin." },
        Preset {
            name: "Wash",
            hint: "Repeat sits where the echo feeds itself. It hangs on and turns to a dirty \
                   wash.",
        },
    ],
    modes: ["Wail", "Pulse", "Two Tone", "Fall"],
    about: About {
        version: "Version {version}",
        what: "A dub sound system mixer for your DAW: a preamp with five kills, an echo with a \
               tape deck row, a siren, a drum and a spring reverb crash.",
        inspired: "Inspired by Control Tower, the mixer of the radio on Talawa.fm.",
        talawa: "Talawa.fm: roots, dub and sound system culture. Upcoming dances and sessions \
                 from sounds around the world.",
        visit: "Visit talawa.fm",
        source: "Source code",
        license: "Free software, under the MIT license.",
        language: "Language",
        close: "Close",
    },
};
