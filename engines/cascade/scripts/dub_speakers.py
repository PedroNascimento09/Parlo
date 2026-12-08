# SPDX-License-Identifier: AGPL-3.0-only
import numpy as np

from dub_model import SAMPLE_RATE

MATCH = 0.55
MIN_SECONDS = 0.6


def embedder():
    from parlo_cascade.speakers import Embedder, MissingSpeakerModel

    try:
        return Embedder()
    except MissingSpeakerModel as error:
        raise SystemExit(str(error)) from error


def unit(vector):
    norm = float(np.linalg.norm(vector))
    return vector / norm if norm else vector


def embed_pieces(embedder, samples, pieces):
    vectors = []
    for piece, _ in pieces:
        window = samples[piece.start : piece.end]
        if len(window) < int(MIN_SECONDS * SAMPLE_RATE):
            vectors.append(None)
            continue
        try:
            vectors.append(np.asarray(embedder(window), dtype=np.float32))
        except ValueError:
            vectors.append(None)
    return vectors


def cluster(vectors, match=MATCH):
    centres = []
    labels = []
    for vector in vectors:
        if vector is None:
            labels.append(None)
            continue
        known = unit(vector)
        scores = [float(known @ unit(centre)) for centre in centres]
        best = int(np.argmax(scores)) if scores else -1
        if best >= 0 and scores[best] >= match:
            labels.append(best)
            centres[best] = centres[best] + vector
        else:
            centres.append(vector.copy())
            labels.append(len(centres) - 1)
    return fill(labels)


def fill(labels):
    known = [label for label in labels if label is not None]
    if not known:
        return [0 for _ in labels]
    first = known[0]
    filled = []
    current = first
    for label in labels:
        if label is not None:
            current = label
        filled.append(current)
    return filled


def names(labels):
    order = []
    for label in labels:
        if label not in order:
            order.append(label)
    return [f"S{order.index(label) + 1}" for label in labels]


def voices(labels, available):
    if not available:
        return [None for _ in labels]
    order = []
    for label in labels:
        if label not in order:
            order.append(label)
    return [available[order.index(label) % len(available)] for label in labels]


def plan(embedder, samples, pieces, available):
    labels = cluster(embed_pieces(embedder, samples, pieces))
    return names(labels), voices(labels, available)
