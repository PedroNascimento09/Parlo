# Python client

A single-file client for a local Parlo server. Standard library only, nothing
to install.

```python
from parlo_client import Client

client = Client("http://127.0.0.1:8787", token="...")

client.speak("Bom dia. [louder] Alto.", voice="voice-pt")   # WAV bytes
client.speak_dialogue([("voice-pt", "Bom dia."), ("voice-en", "Hello.")])
client.preview_voice("voice-pt")                            # sample in its language
client.transcribe(open("recording.wav", "rb").read())       # {"text": ...}
client.denoise("/home/you/noisy.wav")                       # server-side paths
```

Everything runs offline against your own machine. Square-bracket tags direct
the words that follow them in 17 language groups: `[whispering]`,
`[sussurrando]`, `[louder]`, `[quieter]`, `[slow]`, `[fast]`, `[pause]`,
`[sigh]`. A tag is never spoken.

Run the tests with `python -m unittest discover -s tests`.
