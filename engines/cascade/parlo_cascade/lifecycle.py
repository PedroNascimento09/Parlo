from .engine import *

class LifecycleMixin:
    def loaded_units(self) -> tuple[str, ...]:
        units = []
        if self._stt is not None:
            units.append("recognition")
        if self._translator is not None:
            units.append("translation")
        if self._writers:
            units.append("dictation translation")
        if self._tts is not None:
            units.append("voice")
        return tuple(units)

    def _touch(self, unit: str) -> None:
        self.touched[unit] = time.time()

    def policy(self, unit: str) -> tuple[int, str]:
        default, policies, _ = policy_table()
        if unit in policies:
            return policies[unit], "model"
        return default, "global"

    def lifecycle(self, now: float | None = None) -> dict:
        moment = time.time() if now is None else now
        _, _, manage = policy_table()
        loaded = set(self.loaded_units())
        units = []
        for unit in UNITS:
            minutes, origin = self.policy(unit)
            used = self.touched.get(unit)
            units.append(
                {
                    "unit": unit,
                    "state": "loaded" if unit in loaded else "unloaded",
                    "idle_seconds": None if used is None else max(0, int(moment - used)),
                    "policy": minutes,
                    "policy_origin": origin,
                }
            )
        return {"manage": manage, "units": units}

    def load_unit(self, unit: str) -> None:
        if unit == "recognition":
            self._load_stt()
        elif unit == "translation":
            self._load_translation()
        elif unit == "dictation translation":
            self._load_writer(self.target)
        elif unit == "voice":
            self._load_voice()
        else:
            raise ValueError(f"unknown unit {unit}")
        self._touch(unit)

    def unload_unit(self, unit: str) -> bool:
        if unit == "recognition":
            held = self._stt is not None
            self._stt = None
        elif unit == "translation":
            held = self._translator is not None
            self._translator = None
        elif unit == "dictation translation":
            held = bool(self._writers)
            self._writers.clear()
        elif unit == "voice":
            held = self._tts is not None
            self._release_voice()
        else:
            raise ValueError(f"unknown unit {unit}")
        self.touched.pop(unit, None)
        return held

    def unload_if_idle(self, now: float | None = None) -> tuple[str, ...]:
        _, _, manage = policy_table()
        if not manage:
            return ()
        moment = time.time() if now is None else now
        dropped = []
        for unit in self.loaded_units():
            minutes, _ = self.policy(unit)
            if minutes <= 0:
                continue
            used = self.touched.get(unit)
            if used is None or moment - used < minutes * 60:
                continue
            if self.unload_unit(unit):
                dropped.append(unit)
        return tuple(dropped)

