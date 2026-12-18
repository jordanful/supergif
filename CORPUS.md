# Extended benchmark corpus

All additions use five-second, 100-frame excerpts at 20 fps. The preparation script strips audio, scales and center-crops to the stated dimensions, then encodes lossless FFV1. Original downloads are verified against SHA-256 hashes in expand.py. The original egret, elephant and orbit clips are unchanged.

| Clip | Source and author | License | Start | Dimensions | Content |
|:--|:--|:--|--:|:--|:--|
| train | [Train street, Hanoi](https://commons.wikimedia.org/wiki/File:Train_street_20220807_1205.webm) by L. Shyamal | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 0 s | 270×480 | Fast portrait pan, moving train and traffic |
| surf | [Body surfing a wave](https://commons.wikimedia.org/wiki/File:Body_surfing_a_wave.webm) by JaredMcKenzie | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 6 s | 640×360 | Handheld rotation, foam and underwater transition |
| sunset | [Clouds at sunset (time lapse)](https://commons.wikimedia.org/wiki/File:Clouds_at_sunset_(time_lapse).webm) by Editor | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) | 2 s | 512×288 | Smooth low-contrast sky, subtle changes in hue |
| wiki | [Screen Recording 2026-03-20](https://commons.wikimedia.org/wiki/File:Screen_Recording_2026-03-20_at_6.49.19_PM.webm) by NS2000000000 | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 10 s | 854×408 | Wikipedia sandbox recording, fine text and saturated highlights |
| terminal | [EDEX-UI terminal emulator](https://commons.wikimedia.org/wiki/File:EDEX-UI_terminal_emulator.webm) by NairobiPapel | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) | 253 s | 640×360 | Dark Linux desktop, fine UI text and telemetry |
| aerial | [Aerial Surfing](https://commons.wikimedia.org/wiki/File:Aerial_Surfing.webm) by Daniel Peckham | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) | 0 s | 854×480 | Moving camera, turbulent water, edit between shots |
| flight | [Flight over clouds](https://commons.wikimedia.org/wiki/File:Flight_over_clouds.webm) by L. Shyamal | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 3 s | 270×480 | Aircraft wing, cloud texture, bright sky and dark window |

The 512×288 **edit** clip alternates one-second excerpts from sunset at 16 s, surf at 1 s, wiki at 21 s, surf at 12 s and sunset at 24 s. They use distinct time ranges from the individual tests but share sources. The four hard cuts are at frame indices 20, 40, 60 and 80. Credits and licenses above apply to the edited excerpts.

The development set omits aerial, flight and terminal. The three held-out sources are included in full comparisons. None of the clips are a substitute for testing your specific inputs.
