# Parlo TypeScript client

Generated from `docs/openapi.json` by `tools/openapi_sdk.py`. Do not edit
`parlo.ts` by hand.

```ts
import { Parlo } from "./parlo";

const parlo = new Parlo({ token: "<the token parlo serve prints>" });
const wav = await parlo.createSpeech({ input: "Hello.", voice: "voice-pt" });
const { voices } = await parlo.listVoices({ gender: "female" });
```

`createSpeech`, `createVoiceSpeech` and `createDialogue` answer a `Blob`.
Transcription answers `Transcription`. A failed request throws `ParloError`
with `status` and the message the server sent.

Regenerate after changing the spec:

```
py -3 tools/openapi_sdk.py
```

`py -3 tools/openapi_sdk.py --check` exits non-zero when the committed client
and the spec have drifted apart.
