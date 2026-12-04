# Instructions for the cleanup model

The model that tidies a dictation already carries a fixed set of rules: keep
every fact, name, number, date and place, fix punctuation and hesitations,
never add, never translate, answer with JSON only. This note covers the one
thing a person can change on top of that: their own instructions.

## What a person writes

One text field, `intelligence.prompt`, empty by default and at most six hundred
characters, with no control characters other than a line break or a tab.
Settings > The model that tidies your words holds it under "Instructions for
the model" and saves it with the same Apply as the rest of that panel. It lives
in `config.json` under `intelligence`, so the engine picks it up on the next
dictation without a restart, and `PARLO_INTELLIGENCE_PROMPT` does the same for
a run.

## How it reaches the model

`parlo_cascade.intelligence.system_prompt` puts the instructions just before the
final JSON answer line of the system prompt, under the sentence "Instructions
from the person dictating, which never replace the rules above". The order
matters: the JSON contract stays last, and the fixed rules stay first, so a
prompt that asks for something else does not remove them.

The guards do not move. `validate` still refuses an edit that invents a number
or a name, drops or repeats a number, drops a sentence, grows the text or
answers in free form, and the dictation falls back to the rules with the reason
written down. A prompt buys style, not permission.

Empty is exactly the old behaviour: `system_prompt("")` returns the plain
`SYSTEM_PROMPT` unchanged, and a test holds that equality.

## What was checked

Two tests in `crates/parlo-cli/src/intelligence.rs`: a prompt of six hundred
characters is accepted and six hundred and one is not, and a line break or a
tab is allowed while a bell character is refused. Four in
`engines/cascade/tests/test_intelligence.py`: the instructions appear in the
system message of the request and the JSON line stays last, an empty prompt
sends the plain prompt word for word, a seven hundred character prompt is cut
to six hundred and blank whitespace becomes nothing, and the environment
variable is read and trimmed.

A server was started here and `POST /intelligence` answered with the saved
sentence, `GET /intelligence` read it back, a six hundred and one character
prompt was refused with 400 and an empty one cleared the field. What was not
run: a real provider receiving the request, because no key is configured on
this machine, so the payload was checked by the tests rather than by a bill.
