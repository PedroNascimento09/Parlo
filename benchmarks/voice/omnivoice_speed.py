import argparse
import json
import time

import torch

SENTENCE = "A cidade ficou em silêncio quando o comboio partiu às oito da manhã."
DESIGN = "female, middle-aged, low pitch, portuguese accent"


def load(path, threads, dtype):
    torch.set_num_threads(threads)
    from omnivoice import OmniVoice

    started = time.time()
    model = OmniVoice.from_pretrained(path, device_map="cpu", dtype=dtype)
    return model, round(time.time() - started, 2)


def speak(model, text, language, design, steps, guidance, speed=1.0):
    from omnivoice import OmniVoiceGenerationConfig

    config = OmniVoiceGenerationConfig(num_step=steps, guidance_scale=guidance)
    started = time.time()
    audio = model.generate(
        text=text,
        language=language,
        instruct=design,
        speed=speed,
        generation_config=config,
    )
    elapsed = time.time() - started
    seconds = len(audio[0]) / 24000
    return {
        "seconds": round(elapsed, 2),
        "audio": round(seconds, 2),
        "rtf": round(elapsed / seconds, 2),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--model", required=True)
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument("--steps", default="32,24,16,12")
    parser.add_argument("--guidance", type=float, default=2.0)
    parser.add_argument("--text", default=SENTENCE)
    parser.add_argument("--language", default="pt")
    parser.add_argument("--design", default=DESIGN)
    parser.add_argument("--speed", type=float, default=1.0)
    parser.add_argument("--clone", action="store_true")
    args = parser.parse_args()

    model, seconds = load(args.model, args.threads, torch.float32)
    print(json.dumps({"load": seconds, "threads": args.threads}), flush=True)
    speak(model, "Olá.", args.language, args.design, 8, args.guidance)
    if args.clone:
        import os
        import tempfile

        import soundfile

        reference = os.path.join(tempfile.gettempdir(), "parlo-omnivoice-reference.wav")
        sample = model.generate(
            text="Esta é a minha voz.", language=args.language, instruct=args.design, num_step=8
        )[0]
        soundfile.write(reference, sample, 24000)
        for preprocess in (True, False):
            started = time.time()
            prompt = model.create_voice_clone_prompt(
                reference, preprocess_prompt=preprocess
            )
            built = round(time.time() - started, 2)
            started = time.time()
            model.generate(
                text=args.text,
                language=args.language,
                voice_clone_prompt=prompt,
                speed=args.speed,
                num_step=8,
            )
            elapsed = round(time.time() - started, 2)
            print(
                json.dumps(
                    {
                        "prompt": built,
                        "clone": elapsed,
                        "preprocess": preprocess,
                        "speed": args.speed,
                    }
                ),
                flush=True,
            )
        started = time.time()
        model.generate(
            text=args.text,
            language=args.language,
            ref_audio=reference,
            speed=args.speed,
            preprocess_prompt=False,
            num_step=8,
        )
        print(
            json.dumps(
                {"reference": round(time.time() - started, 2), "speed": args.speed}
            ),
            flush=True,
        )
        return
    for steps in [int(value) for value in args.steps.split(",") if value]:
        args.speed = args.speed
        for language in [args.language, None]:
            result = speak(
                model, args.text, language, args.design, steps, args.guidance, args.speed
            )
            result.update({"steps": steps, "language": language})
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
