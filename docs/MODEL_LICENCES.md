# Model licences

Parlo speaks through models other people trained. Each one arrives under its own licence, and the licence decides how the model can ship. Some licences allow Parlo to include the weights and let anyone use them, including for paid work. Others allow only non-commercial use. Parlo keeps those in a separate group with stricter handling.

## Commercial-safe models

These weights can be bundled with Parlo and used for any purpose, including paid work. The table lists what Parlo tracks per engine.

| Engine | Weights licence | Ships with Parlo | Commercial use of the model | Commercial use of generated audio |
| --- | --- | --- | --- | --- |
| Kokoro 82M | Apache-2.0 | Yes | Yes | Yes |
| Pocket TTS | CC-BY-4.0 | Yes, with attribution | Yes | Yes |
| Chatterbox, including pt-PT and pt-BR finetunes | MIT | Yes | Yes | Yes |
| Qwen3-TTS 0.6B / 1.7B | Apache-2.0 | Yes | Yes | Yes |
| CosyVoice 2 / 3 | Apache-2.0 | Yes | Yes | Yes |
| Dia, Dia2, Zonos | Apache-2.0 | Possible | Yes | Yes |
| Piper voices | Per-voice dataset licence | Only after checking the voice | Varies per voice | Varies per voice |

Attribution is the main obligation for the CC-BY group. Each Piper voice carries its own dataset licence, and some of those are non-commercial, so a voice only ships after its licence is checked. Kokoro's weights are Apache-2.0, but the training data behind some individual voices has been questioned in the project's issue tracker, so commercial use of a specific Kokoro voice deserves the same check.

Portuguese note: Kokoro covers Brazilian Portuguese only. Chatterbox is the only engine here with dedicated European Portuguese and Brazilian Portuguese checkpoints. Pocket TTS lists a Portuguese model without naming a dialect; the maintainer's listening panel rated its Portuguese voices as Brazilian.

## Non-commercial models

CC-BY-NC (OmniVoice) and the Fish Audio Research License (Fish S2-Pro) allow only non-commercial use. Parlo never ships these weights and never redistributes them. The weights enter the machine only by download from the model's own public source, at the moment the user chooses the engine. Before the engine runs, the app shows the licence and what it forbids, and the engine stays locked until the user accepts it for their own use.

Parlo makes no promise of commercial use for such engines, never appears beside them in advertising, and drops the engine if the project ever becomes monetised. A user who wants the generated audio for paid work needs a separate licence from the rights holder. The OmniVoice authors have said on the project's issue tracker that they do not grant a commercial licence, so that path is closed unless they change their position.

OmniVoice also carries a chain of other licences. The model builds on a Higgs Audio 2 tokenizer and Meta Llama components, each under its own terms, so the stack is three licences deep, not one. The Llama licence adds its own conditions, including the monthly-active-user threshold and attribution in derivatives.

## What counts as commercial

Creative Commons defines NonCommercial as not primarily intended for or directed toward commercial advantage or monetary compensation. Paid client work, advertising, products and subscriptions sit inside that. Donations and sponsorship aimed at the project also read as monetary compensation under a broad reading, which is why Parlo stays non-commercial while these engines exist.

## Fine-tuning

Fine-tuning follows the licence of the weights being trained.

Apache-2.0 and MIT weights can be fine-tuned, and the fine-tuned weights can be redistributed under the same licence, with a copy of the licence text and a record of what changed. CC-BY weights behave the same way with attribution added.

Fine-tuning CC-BY-NC or research-licensed weights produces a derivative that inherits the non-commercial terms. A fine-tune of OmniVoice cannot be used for paid work. Llama-licensed derivatives carry the Llama conditions on top.

Training data usually governs the model. A fine-tune is only as commercial as the data behind it. Piper's voice cards name the dataset licence per voice, and the fine-tune chain has to be walked before anyone calls a voice commercial.

Voice identity is separate from the model licence. Cloning a real person's voice needs that person's permission under any model licence. Parlo's clone flow records consent, and a voice downloaded from the internet is treated as a personal reference, never as material Parlo redistributes.

## Fine-tuning as the way to a European Portuguese voice

Qwen3-TTS is Apache-2.0 and Chatterbox is MIT, so both can be fine-tuned on licensed European Portuguese recordings and the result stays commercial-safe. Chatterbox European Portuguese finetunes already exist as MIT weights. Pocket TTS (CC-BY-4.0) can also be fine-tuned, and the fine-tune stays commercial-safe with attribution. Fine-tuning is the path Parlo takes for the European Portuguese gap, and it runs on GPU hardware. No non-commercial model is involved.

## Enforcement

The engine registry records the licence of every engine, and the app reads it before downloading or running anything. LICENSES.md at the repository root is generated by `tools/licenses.py` and lists what ships. A registered engine without a recorded licence fails the build.

This page is not legal advice. Where the wording here and a rights holder's terms differ, the rights holder's terms win.
