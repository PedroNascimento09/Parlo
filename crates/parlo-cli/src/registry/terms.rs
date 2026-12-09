// SPDX-License-Identifier: AGPL-3.0-only

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allowed,
    WithTerms,
    NotAllowed,
    Unverified,
    Yours,
    NotApplicable,
}

impl Verdict {
    pub fn state(self) -> &'static str {
        match self {
            Verdict::Allowed | Verdict::WithTerms => "yes",
            Verdict::NotAllowed => "no",
            Verdict::Unverified => "unknown",
            Verdict::Yours => "yours",
            Verdict::NotApplicable => "na",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Verdict::Allowed => "Allowed",
            Verdict::WithTerms => "Allowed, with the same terms",
            Verdict::NotAllowed => "Not allowed",
            Verdict::Unverified => "Not verified",
            Verdict::Yours => "Your responsibility",
            Verdict::NotApplicable => "Not applicable",
        }
    }
}

pub struct Component {
    pub name: &'static str,
    pub licence: &'static str,
    pub url: &'static str,
    pub note: &'static str,
}

pub struct Sheet {
    pub id: &'static str,
    pub code: &'static str,
    pub rights: &'static str,
    pub licence_url: &'static str,
    pub model_url: &'static str,
    pub notice: &'static str,
    pub model_use: Verdict,
    pub audio_use: Verdict,
    pub sharing: Verdict,
    pub consent: Verdict,
    pub notes: &'static [&'static str],
    pub technical: &'static [&'static str],
    pub install: &'static [&'static str],
    pub components: &'static [Component],
}

const OMNIVOICE_PAGE: &str = "https://huggingface.co/k2-fsa/OmniVoice";
const INDEXTTS_PAGE: &str = "https://huggingface.co/IndexTeam/IndexTTS-2/blob/main/LICENSE.txt";

pub const SHEETS: &[Sheet] = &[
    Sheet {
        id: "omnivoice",
        code: "CC-BY-NC-4.0",
        rights: "k2-fsa, the OmniVoice authors",
        licence_url: OMNIVOICE_PAGE,
        model_url: OMNIVOICE_PAGE,
        notice: "OmniVoice weights are CC BY-NC 4.0. Neither the weights nor the audio they generate may be used for commercial purposes. Accepting these terms lets you read and design voices for your own non commercial work. It does not make a commercial use allowed, and the responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotAllowed,
        sharing: Verdict::WithTerms,
        consent: Verdict::Yours,
        notes: &[
            "The licence covers the weights and the audio they generate. It does not cover a voice you have no permission to copy.",
            "Cloning needs the recorded permission of the person the voice belongs to. Parlo asks for it in Cloning and keeps the note beside the profile.",
            "Parlo reads the terms from the checkpoint page and does not republish them. If the authors change the page, the page is the newer text.",
        ],
        technical: &[
            "Engine id omnivoice, sidecar engines/tts-omnivoice, runs on the processor.",
            "It reads and designs every voice the Voices page lists, one set of weights for all of them.",
            "Audio stays on this computer: the engine writes a file and nothing is uploaded.",
        ],
        install: &[
            "Parlo fetches the repository k2-fsa/OmniVoice into the models folder, under omnivoice.",
            "No account is needed and no token is sent unless you saved one for a gated repository.",
            "The switch is off until the terms are accepted. After that, Settings and the Voices page can turn it on.",
        ],
        components: &[],
    },
    Sheet {
        id: "indextts",
        code: "bilibili IndexTTS2 model licence",
        rights: "The bilibili IndexTTS team",
        licence_url: INDEXTTS_PAGE,
        model_url: INDEXTTS_PAGE,
        notice: "IndexTTS-2 weights come under the bilibili IndexTTS2 model licence, which carries its own conditions and is not an open source licence. Parlo does not grant you commercial rights to them and does not ship them. Accepting lets you fetch the weights and read on your own machine. The responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::Unverified,
        audio_use: Verdict::Unverified,
        sharing: Verdict::WithTerms,
        consent: Verdict::Yours,
        notes: &[
            "The licence text sits beside the weights and is the newer text when it changes.",
            "Cloning needs the recorded permission of the person the voice belongs to.",
            "Parlo does not republish the terms; the page in the repository is the source.",
        ],
        technical: &[
            "Engine id indextts, sidecar engines/tts-indextts, runs on the processor and asks for a gpu.",
            "It reads voice-indextts-clone from a reference recording, in Chinese or English.",
            "Audio stays on this computer: the engine writes a file and nothing is uploaded.",
        ],
        install: &[
            "Parlo fetches the repository IndexTeam/IndexTTS-2 into the models folder, under indextts.",
            "Point the indextts2 command at that folder once, and it uses the weights from then on.",
            "The switch stays off until the terms are accepted.",
        ],
        components: &[],
    },
    Sheet {
        id: "parlo-v1",
        code: "CC-BY-NC-4.0",
        rights: "The Parlo project, on a k2-fsa/OmniVoice base",
        licence_url: OMNIVOICE_PAGE,
        model_url: "",
        notice: "Parlo v1 is a fine-tune of OmniVoice, so it inherits CC BY-NC 4.0. Neither the weights nor the audio they generate may be used for commercial purposes. The checkpoint is not published; the recipe is. Accepting does not make a commercial use allowed, and the responsibility for the use is yours.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotAllowed,
        sharing: Verdict::Unverified,
        consent: Verdict::Yours,
        notes: &[
            "The checkpoint stays on this computer and is not offered for download to anyone else.",
            "The recipe and the training data notes are in the repository, so the tune can be rebuilt.",
            "The base licence travels with the tune: the narrower terms of OmniVoice apply to this checkpoint too.",
        ],
        technical: &[
            "Engine id parlo-v1, sidecar engines/tts-parlo-v1, runs on the processor.",
            "It reads the single voice voice-parlo-v1.",
        ],
        install: &[
            "The weights are built here from the published recipe, not fetched from a repository.",
            "Parlo keeps them in the models folder under parlo-v1.",
        ],
        components: &[Component {
            name: "k2-fsa/OmniVoice",
            licence: "CC-BY-NC-4.0, non commercial",
            url: OMNIVOICE_PAGE,
            note: "The base checkpoint this tune starts from. Its terms reach the tune and the audio it makes.",
        }],
    },
    Sheet {
        id: "fish",
        code: "Fish S2-Pro research licence",
        rights: "Fish Audio",
        licence_url: "https://huggingface.co/fishaudio/s2-pro",
        model_url: "https://huggingface.co/fishaudio/s2-pro",
        notice: "Fish S2-Pro ships under a research licence, which is narrower than non commercial. It allows research use. Accepting it does not turn a commercial use into a research use, and it does not authorise professional or commercial use of the model or of the audio it generates. The responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotAllowed,
        sharing: Verdict::Unverified,
        consent: Verdict::Yours,
        notes: &[
            "A research licence is not a free licence with a commercial ban. It states the uses it allows, and anything else is outside it.",
            "Parlo does not redistribute the weights. The download goes from the authors' page to this computer.",
            "Cloning a voice needs the recorded permission of the person the voice belongs to.",
        ],
        technical: &[
            "Engine id fish, sidecar engines/tts-fish, runs on the processor.",
            "It clones from a short reference recording. The recording never leaves this computer.",
        ],
        install: &[
            "Parlo fetches the repository fishaudio/s2-pro into the models folder, under fish.",
            "The repository may ask for a Hugging Face token: accept the terms on the model page with your own account, then save a read token in Settings, Licences.",
        ],
        components: &[],
    },
    Sheet {
        id: "outetts",
        code: "CC-BY-NC-SA-4.0",
        rights: "OuteAI, the OuteTTS authors",
        licence_url: "https://huggingface.co/OuteAI/Llama-OuteTTS-1.0-1B",
        model_url: "https://huggingface.co/OuteAI/Llama-OuteTTS-1.0-1B",
        notice: "OuteTTS 1.0 weights are CC BY-NC-SA 4.0. They may not be used for commercial purposes, and a work built from them carries the same licence. Accepting these terms lets you read and clone voices for your own non commercial work. It does not make a commercial use allowed, and the responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::Unverified,
        sharing: Verdict::WithTerms,
        consent: Verdict::Yours,
        notes: &[
            "The ShareAlike clause reaches a model built from this one; the licence does not say plainly whether plain audio counts as such a work.",
            "Cloning needs the recorded permission of the person the voice belongs to. Parlo asks for it in Cloning and keeps the note beside the profile.",
            "Parlo reads the terms from the checkpoint page and does not republish them. If the authors change the page, the page is the newer text.",
        ],
        technical: &[
            "Engine id outetts, sidecar engines/tts-outetts, runs on the processor and asks for a gpu.",
            "It reads 23 languages and clones voice-outetts-clone from a reference recording.",
            "A Whisper reader writes the transcript of the reference once per profile, and the recording stays on this computer.",
        ],
        install: &[
            "Parlo fetches the repository OuteAI/Llama-OuteTTS-1.0-1B into the models folder, under outetts.",
            "The download starts only after the terms are accepted, and the receipt records the terms you read.",
        ],
        components: &[],
    },
    Sheet {
        id: "xtts",
        code: "CPML, Coqui Public Model License",
        rights: "Coqui",
        licence_url: "https://coqui.ai/cpml",
        model_url: "https://huggingface.co/coqui/XTTS-v2",
        notice: "XTTS-v2 weights and the audio they generate are under the Coqui Public Model License, which allows non commercial use only. Accepting these terms does not make a commercial use allowed, and the responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotAllowed,
        sharing: Verdict::Unverified,
        consent: Verdict::Yours,
        notes: &[
            "The CPML is a model licence written for this checkpoint. Read it before you publish anything made with it.",
            "The runtime around the weights has its own licence, MPL-2.0, which is not the model licence.",
            "Cloning a voice needs the recorded permission of the person the voice belongs to.",
        ],
        technical: &[
            "Engine id xtts, sidecar engines/tts-xtts, runs on the processor.",
            "It clones from a short reference recording and reads several languages with one set of weights.",
        ],
        install: &[
            "Parlo fetches the checkpoint files into the models folder, under xtts.",
            "The download starts only after the terms are accepted, and the receipt records the terms you read.",
        ],
        components: &[],
    },
    Sheet {
        id: "mbrola",
        code: "MBROLA voice terms, non commercial",
        rights: "The MBROLA project and the voice authors",
        licence_url: "",
        model_url: "",
        notice: "MBROLA and its voices carry their own non commercial terms. Accepting these terms does not make a commercial use allowed, and the responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotAllowed,
        sharing: Verdict::Unverified,
        consent: Verdict::NotApplicable,
        notes: &[
            "MBROLA is a diphone synthesiser: it joins recorded pieces of a voice, it does not copy a new one.",
            "The voices are distributed by the MBROLA project, each with its own terms.",
            "Parlo has no page to link here for these terms. The copy that came with your MBROLA voices is the text that counts.",
        ],
        technical: &[
            "Engine id mbrola, runs from the command line on this computer.",
            "It reads the one voice Parlo ships a profile for, voice-mbrola-pt.",
        ],
        install: &[
            "Parlo uses the MBROLA binary and voices already installed on this computer.",
            "There is nothing to download from Parlo.",
        ],
        components: &[],
    },
    Sheet {
        id: "balcon",
        code: "Proprietary, free to use",
        rights: "The Balabolka authors",
        licence_url: "",
        model_url: "",
        notice: "Balabolka is a free Windows program, and its voice comes with it. Parlo does not ship the program and cannot show its terms. The licence you accepted when you installed Balabolka applies, and Parlo cannot say what it allows for audio you publish.",
        model_use: Verdict::Unverified,
        audio_use: Verdict::Unverified,
        sharing: Verdict::NotApplicable,
        consent: Verdict::Yours,
        notes: &[
            "Parlo calls the program on this computer. It does not download the voice and it does not copy it.",
            "Read the terms that came with Balabolka before you publish what it reads.",
        ],
        technical: &[
            "Engine id balcon, runs from the command line on this computer.",
            "It reads the one voice Parlo ships a profile for, voice-balcon-en.",
        ],
        install: &[
            "Nothing to download: the program and its voice are already on this computer.",
            "Parlo only calls the program, and the audio it writes stays here.",
        ],
        components: &[],
    },
    Sheet {
        id: "sapi",
        code: "Proprietary system voice",
        rights: "Microsoft, with Windows",
        licence_url: "",
        model_url: "",
        notice: "This voice is part of Windows. Parlo does not ship it and cannot show its terms. The Windows licence applies, and Parlo cannot say what it allows for audio you publish.",
        model_use: Verdict::Unverified,
        audio_use: Verdict::Unverified,
        sharing: Verdict::NotApplicable,
        consent: Verdict::Yours,
        notes: &[
            "Parlo calls the voice Windows already has. It does not download or copy it.",
            "Read the Windows terms before you publish what this voice reads.",
        ],
        technical: &[
            "Engine id sapi, runs from the command line on this computer.",
            "It reads the one voice Parlo ships a profile for, voice-sapi-pt.",
        ],
        install: &[
            "Nothing to download: the voice is part of this computer.",
            "Parlo only calls it, and the audio it writes stays here.",
        ],
        components: &[],
    },
    Sheet {
        id: "say",
        code: "Proprietary system voice",
        rights: "Apple, with macOS",
        licence_url: "",
        model_url: "",
        notice: "This voice is part of macOS. Parlo does not ship it and cannot show its terms. The macOS licence applies, and Parlo cannot say what it allows for audio you publish.",
        model_use: Verdict::Unverified,
        audio_use: Verdict::Unverified,
        sharing: Verdict::NotApplicable,
        consent: Verdict::Yours,
        notes: &[
            "Parlo calls the voice macOS already has. It does not download or copy it.",
            "Read the macOS terms before you publish what this voice reads.",
        ],
        technical: &[
            "Engine id say, runs from the command line on this computer.",
            "It reads the one voice Parlo ships a profile for, voice-say-en.",
        ],
        install: &[
            "Nothing to download: the voice is part of this computer.",
            "Parlo only calls it, and the audio it writes stays here.",
        ],
        components: &[],
    },
    Sheet {
        id: "mt-nllb-200",
        code: "CC-BY-NC-4.0",
        rights: "Meta AI, the NLLB team",
        licence_url: "https://huggingface.co/facebook/nllb-200-distilled-600M",
        model_url: "https://huggingface.co/facebook/nllb-200-distilled-600M",
        notice: "NLLB-200 distilled 600M is CC BY-NC 4.0. Neither the weights nor the text they produce may be used for commercial purposes. Accepting these terms lets you translate with it on this computer. It does not make a commercial use allowed, and the responsibility for the use is yours, not the maintainer's.",
        model_use: Verdict::NotAllowed,
        audio_use: Verdict::NotApplicable,
        sharing: Verdict::WithTerms,
        consent: Verdict::NotApplicable,
        notes: &[
            "The model translates text between any two of its 24 languages. It does not read aloud and it does not copy a voice.",
            "It is a library option, not part of a mode: pick it when you want Meta's model and accept the non commercial terms. Parlo sets PARLO_CASCADE_MT=nllb by itself when the files are here and the terms are accepted.",
            "Measured here on one sentence per pair: pt to en in 3.38 s after an 8.32 s load, en to fr in 6.77 s after 11.59 s, on the processor. The pt to en sentence lost its verb.",
        ],
        technical: &[
            "Model id mt-nllb-200, runs through transformers on the processor, 24 languages.",
            "The weights are 2,482,655,255 bytes on disk and need about 3 GB of memory to load.",
            "The files live in the models folder under nllb-200.",
        ],
        install: &[
            "Parlo fetches the repository facebook/nllb-200-distilled-600M: config.json, pytorch_model.bin and sentencepiece.bpe.model, about 2.4 GB.",
            "The download starts only after the terms are accepted. Parlo keeps the receipt with the time and the fingerprint of the text you read.",
            "The model is used as soon as it is installed and its terms are accepted, so the app needs no setting.",
        ],
        components: &[],
    },
    Sheet {
        id: "mt-m2m100-418m",
        code: "MIT",
        rights: "Meta AI, the M2M-100 team",
        licence_url: "https://huggingface.co/facebook/m2m100_418M",
        model_url: "https://huggingface.co/facebook/m2m100_418M",
        notice: "M2M100 418M is MIT licensed. You may use the weights and the text they produce, including for commercial purposes, if the copyright notice and the permission notice travel with them. Parlo keeps that notice in the model folder. The maintainer gives no warranty.",
        model_use: Verdict::Allowed,
        audio_use: Verdict::NotApplicable,
        sharing: Verdict::Allowed,
        consent: Verdict::NotApplicable,
        notes: &[
            "One model translates between any two of 100 languages, 9,900 directions, so it replaces a pack for every pair.",
            "It is the translator of the Rich, Complete and Dubbing modes. Parlo sets PARLO_CASCADE_MT=m2m100 by itself when the files are here.",
            "It is the only translator here that allows commercial use and covers every language the app lists.",
        ],
        technical: &[
            "Model id mt-m2m100-418m, 418 million parameters, runs through transformers on the processor.",
            "The weights are about 1.9 GB on disk and need about 2.5 GB of memory to load.",
            "The files live in the models folder under m2m100-418m.",
        ],
        install: &[
            "Parlo fetches the repository facebook/m2m100_418M: config.json, pytorch_model.bin, sentencepiece.bpe.model and the tokenizer files, about 1.9 GB.",
            "The licence allows the use, so there is no gate and no receipt to keep.",
            "The model is used as soon as it is installed, so the app needs no setting.",
        ],
        components: &[],
    },
    Sheet {
        id: "mt-opus-mul-en",
        code: "CC-BY-4.0",
        rights: "Helsinki-NLP, the OPUS-MT project",
        licence_url: "https://huggingface.co/Helsinki-NLP/opus-mt-mul-en",
        model_url: "https://huggingface.co/Helsinki-NLP/opus-mt-mul-en",
        notice: "Opus-MT many to English is CC BY 4.0. You may use it and the text it produces, including for commercial purposes, if you credit Helsinki-NLP and keep the licence notice. It translates into English only.",
        model_use: Verdict::Allowed,
        audio_use: Verdict::NotApplicable,
        sharing: Verdict::Allowed,
        consent: Verdict::NotApplicable,
        notes: &[
            "One model takes any of 24 languages into English. It cannot go the other way, so Parlo uses it only when the target is English.",
            "It is the fallback translator: Parlo picks it when it is the only multilingual model installed.",
            "It is a Marian model, the same family as the pair packs, trained on many source languages at once.",
        ],
        technical: &[
            "Model id mt-opus-mul-en, runs through transformers on the processor, 24 source languages, English target.",
            "The weights are about 300 MB on disk and need about 600 MB of memory to load.",
            "The files live in the models folder under opus-mul-en.",
        ],
        install: &[
            "Parlo fetches the repository Helsinki-NLP/opus-mt-mul-en: config.json, pytorch_model.bin, source.spm and target.spm, about 300 MB.",
            "The licence allows the use, so there is no gate and no receipt to keep.",
            "The model is used as soon as it is installed, so the app needs no setting.",
        ],
        components: &[],
    },
];

pub fn sheet(id: &str) -> Option<&'static Sheet> {
    SHEETS.iter().find(|sheet| sheet.id == id)
}
