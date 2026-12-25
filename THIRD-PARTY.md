# What Ravn stands on

Ravn is MIT licensed. It downloads these speech models, unchanged unless it says so:

| Model | From | Licence | For |
|---|---|---|---|
| NB-Whisper small | National Library of Norway | Apache 2.0 | Norwegian. Exported to ONNX by Ravn, with the parts that tell when each word was said, and made smaller (int8) |
| Parakeet TDT 0.6b v3 | NVIDIA, exported by the sherpa-onnx project | CC BY 4.0 | 25 European languages |
| Whisper tiny | OpenAI, exported by the sherpa-onnx project | MIT | Which language is spoken |
| Segmentation 3.0 | pyannote, exported by the sherpa-onnx project | MIT | When voices change |
| CAM++, VoxCeleb | WeSpeaker | CC BY 4.0 | Which voice it is |
| Silero VAD | Silero | MIT | When somebody speaks |

And it is built with sherpa-onnx (Apache 2.0), ONNX Runtime (MIT), Symphonia (MPL 2.0), libopus
(BSD), GTK and libadwaita (LGPL), GStreamer (LGPL), and the font Space Grotesk (OFL, in
`packaging/fonts`).
