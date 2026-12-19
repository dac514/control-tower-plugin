Control Tower is a dub sound system mixer for your DAW, as a CLAP and VST3 effect. It is inspired by Control Tower on [Talawa.fm](https://talawa.fm).

## Install

Download the zip for your system. Each zip holds `control-tower.clap` and `control-tower.vst3`. Copy the format that your DAW loads to the plugin folder of your system, then rescan the plugins in your DAW.

| system | zip | CLAP folder | VST3 folder |
|---|---|---|---|
| Linux | `linux-x86_64` | `~/.clap/` | `~/.vst3/` |
| Windows | `windows-x86_64` | `C:\Program Files\Common Files\CLAP\` | `C:\Program Files\Common Files\VST3\` |
| macOS | `macos-universal` | `~/Library/Audio/Plug-Ins/CLAP/` | `~/Library/Audio/Plug-Ins/VST3/` |

## macOS: one extra step

The plugin has no signature from an Apple developer certificate, so macOS blocks it after a download. Copy the plugin to its folder, then run the line of your format in Terminal:

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/CLAP/control-tower.clap
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/control-tower.vst3
```

Then rescan the plugins in your DAW. The [README](https://github.com/dac514/talawafm-plugin#macos-one-extra-step) gives two other ways.

`SHA256SUMS.txt` holds the SHA-256 sum of each zip.
