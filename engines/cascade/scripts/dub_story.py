# SPDX-License-Identifier: AGPL-3.0-only

from dub_takes import *

def render_story(args) -> int:
    try:
        document = json.loads(args.render_lines.read_text(encoding="utf-8"))
    except OSError as error:
        raise SystemExit(f"cannot read the story request: {error}") from error
    except json.JSONDecodeError as error:
        raise SystemExit(f"the story request is not valid JSON: {error}") from error
    if not isinstance(document, dict):
        raise SystemExit("the story request must be an object")
    language = document.get("language")
    items = document.get("lines")
    if not isinstance(language, str) or not language.strip():
        raise SystemExit("the story request has no language")
    if not isinstance(items, list) or not items:
        raise SystemExit("the story request has no lines")
    out = args.out or Path("story.wav")
    srt = args.srt or out.with_suffix(".srt")
    lines_dir = args.lines_dir or out.parent / "lines"
    out.parent.mkdir(parents=True, exist_ok=True)
    lines_dir.mkdir(parents=True, exist_ok=True)
    engine = CascadeEngine(source=language, target=language)
    lines: list[Line] = []
    chunks: list[np.ndarray] = []
    cursor = 0.0
    rendered = 0
    cached = 0
    failed = 0
    for number, item in enumerate(items, start=1):
        if not isinstance(item, dict):
            raise SystemExit(f"story line {number} is not an object")
        identifier = item.get("id")
        text = item.get("text")
        voice = item.get("voice")
        pace = item.get("pace", 1.0)
        if not isinstance(identifier, str) or not identifier:
            raise SystemExit(f"story line {number} has no id")
        if not isinstance(text, str) or not text.strip():
            raise SystemExit(f"story line {number} has no text")
        if voice is not None and (not isinstance(voice, str) or not voice.strip()):
            raise SystemExit(f"story line {number} has an invalid voice")
        if (
            not isinstance(pace, (int, float))
            or isinstance(pace, bool)
            or not math.isfinite(pace)
            or not 0.8 <= pace <= 1.25
        ):
            raise SystemExit(f"story line {number} has an invalid pace")
        name = line_file(identifier, voice, float(pace), text)
        audio = None
        if (lines_dir / name).is_file():
            try:
                audio = read_wav(lines_dir / name)
            except (SystemExit, OSError, EOFError):
                (lines_dir / name).unlink(missing_ok=True)
        if audio is None:
            start = int(cursor * SAMPLE_RATE)
            piece = Segment(start, start + SAMPLE_RATE)
            try:
                line, audio = render_line(
                    engine,
                    np.zeros(1, dtype=np.float32),
                    piece,
                    Cue(identifier, cursor, cursor + 1.0, text, voice, float(pace)),
                    number,
                    cursor + 1.0,
                    text,
                    "natural",
                    1.25,
                    0.9,
                    False,
                    None,
                    None,
                    lines_dir,
                    spoken=text.strip(),
                    text_key=text.strip(),
                )
                rendered += 1
            except Exception as error:
                failed += 1
                lines.append(
                    inspect(
                        Line(
                            start=cursor,
                            end=cursor,
                            source=text,
                            translated=text,
                            id=identifier,
                            voice=voice,
                            slot_end=cursor,
                            failed=True,
                            failure=str(error),
                        ),
                        cursor,
                    )
                )
                print(f"[{number}/{len(items)}] failed: {error}")
                continue
            line = replace(
                line,
                start=cursor,
                end=cursor + len(audio) / SAMPLE_RATE,
                slot_end=cursor + len(audio) / SAMPLE_RATE,
                cached=False,
            )
        else:
            cached += 1
            line = Line(
                start=cursor,
                end=cursor + len(audio) / SAMPLE_RATE,
                source=text,
                translated=text,
                id=identifier,
                voice=voice,
                slot_end=cursor + len(audio) / SAMPLE_RATE,
                file=name,
                cached=True,
            )
        lines.append(line)
        chunks.append(audio)
        cursor = line.end
        if number < len(items):
            chunks.append(np.zeros(int(PAUSE_SECONDS * SAMPLE_RATE), dtype=np.float32))
            cursor += PAUSE_SECONDS
        print(f"[{number}/{len(items)}] {line.start:7.1f}s  {text}")
    track = np.concatenate(chunks) if chunks else np.zeros(0, dtype=np.float32)
    write_wav(out, np.clip(track, -1.0, 1.0))
    write_srt(srt, lines)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(
            json.dumps(
                {
                    "language": language,
                    "out": str(out),
                    "srt": str(srt),
                    "seconds": round(len(track) / SAMPLE_RATE, 2),
                    "rendered": rendered,
                    "cached": cached,
                    "failed": failed,
                    "lines": [line_document(line) for line in lines],
                },
                ensure_ascii=False,
                indent=2,
            ),
            encoding="utf-8",
        )
    print(f"wrote {out}")
    print(f"  rendered {rendered}  cached {cached}  failed {failed}")
    return 1 if failed else 0


def mix_background(track, samples, lines, floor):
    """The voice track with the original under it, lowered where a line speaks.

    This is the one place the duck floor is applied, so a floor that arrives
    from the command line, a saved run or the API takes the same path and lands
    on the same audio.
    """
    envelope = ducking(len(samples), lines, floor=floor)
    return np.clip(track + samples * BACKGROUND_GAIN * envelope, -1.0, 1.0)
