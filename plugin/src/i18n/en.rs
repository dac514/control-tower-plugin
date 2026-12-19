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
            text: "One of five parts of the sound, from lowest to highest. Turn it up or down by \
                   up to 12 dB. The marks around the knob show how loud that part is.",
        },
        kill: Tip {
            name: "Kill {way}",
            text: "Tap to cut that part, and tap again to bring it back. Hold to cut only while \
                   you hold.",
        },
        growl: Tip { name: "Growl", text: "Adds grit to Sub and Bass." },
        sweep: Tip {
            name: "Sweep",
            text: "Cuts the low end step by step, from 70 Hz up to 7.5 kHz. All the way left is \
                   off.",
        },
        echo_send: Tip {
            name: "Echo",
            text: "How much of the music goes into the echo while Send is on.",
        },
        send: Tip {
            name: "Send",
            text: "Tap to send the music into the echo, and tap again to stop. Hold to catch one \
                   word. The repeats ring out.",
        },
        repeat: Tip {
            name: "Repeat",
            text: "How long the echo keeps going. At the very top, it feeds itself.",
        },
        echo_time: Tip {
            name: "Echo Time",
            text: "The gap between repeats. Move it while the echo rings, and the pitch bends.",
        },
        echo_note: Tip {
            name: "Echo Time",
            text: "The note that sets the gap between repeats, from 1/32 to 1/2. T is a triplet \
                   and D is a dotted note.",
        },
        erase: Tip { name: "Erase", text: "Hold to wipe the repeats." },
        echo_level: Tip { name: "Echo Level", text: "How loud the echo and the crash are." },
        crash: Tip { name: "Crash", text: "One hit of spring reverb." },
        base: Tip { name: "Base", text: "One of four pitches, for the siren and the drum." },
        mode: Tip { name: "Mode", text: "The shape of the siren: Wail, Pulse, Two Tone or Fall." },
        beat: Tip {
            name: "Beat",
            text: "How fast the siren moves: 1, 2 or 3. Off holds one note, and Fall sinks once. \
                   Off also stops the wobble of the drum.",
        },
        siren_level: Tip { name: "Siren Level", text: "How loud the siren and the drum are." },
        siren_echo: Tip {
            name: "Siren Echo",
            text: "How much of the siren and the drum goes into the echo.",
        },
        siren: Tip { name: "Siren", text: "Hold to sound the siren." },
        drum: Tip {
            name: "Drum",
            text: "Tap for one hit. Hold to roll. You can play it over the siren.",
        },
        drive: Tip {
            name: "Drive",
            text: "Pushes the sound harder into the echo, by up to 18 dB. The echo comes back \
                   louder and dirtier.",
        },
        lo_cut: Tip {
            name: "Lo Cut",
            text: "Cuts the low end of each repeat. Turn it up for the dub echo: every repeat \
                   gets thinner and climbs.",
        },
        hi_cut: Tip {
            name: "Hi Cut",
            text: "Cuts the top of each repeat. Turn it down for a dull echo that sinks behind \
                   the music.",
        },
        double: Tip {
            name: "\u{d7}2",
            text: "Doubles the echo time, up to 840 ms. The echo also gets darker.",
        },
        sync: Tip {
            name: "Sync",
            text: "Takes the echo time from the tempo of the host. The Echo Time fader then \
                   picks a note.",
        },
        tape_loop: Tip {
            name: "Loop",
            text: "Holds what is in the echo, like a tape loop. Tap to turn it on or off, or \
                   hold to loop only while you hold. Echo Time changes the speed of the loop, \
                   and Erase wipes the part that plays.",
        },
        reverse: Tip {
            name: "Reverse",
            text: "Plays the echo backwards. Tap to turn it on or off, or hold to reverse only \
                   while you hold.",
        },
        dial: Tip {
            name: "Echo Time",
            text: "The red pointer shows the real echo time, from 40 ms to 2 s. The marks below \
                   it show where the tempo puts the notes. The row of ticks shows how loud the \
                   echo is.",
        },
        turn: "Drag up or right to turn it up. Double-click puts it back.",
        slide: "Drag the cap, or click on the scale. Double-click puts it back.",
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
