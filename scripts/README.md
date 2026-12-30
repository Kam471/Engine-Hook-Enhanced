# Scripts

These are for a folder that holds the source as `enginehook source` and the
program's folder as `EngineHook`. `Build-*.cmd` go beside the two, `Start-*.cmd`
into `EngineHook`.

- `Build-RR.cmd`: tests, then the AVX2 build (`enginehook-rr.exe`)
- `Build-Zen.cmd`: builds for Zen 3, Zen 4 and Zen 5

- `Pack-Release.ps1` and `package-files`: the complete package of a build, beside
  `Build-Zen.cmd`, which runs it

NVIDIA's files are not here. The game's files are not here.
