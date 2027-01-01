"""SVERIF oracle policy: inclusive correctly rounded endpoint pressures by caller type."""

from vap_pres_ends import endpoints, model


class RoundedDomain(model.Model):
    """Keep the real formula and solver; round only the inverse domain limits."""

    def __init__(self, unit: str, width: str) -> None:
        """Select the independent limits for this caller type."""
        super().__init__(unit)
        self.limits = tuple(model.mpf(x) for x in endpoints(unit, width))

    def vap_pres_range(self) -> tuple:
        """Owner endpoint decision: even an outward-rounded end is accepted."""
        return self.limits


def evaluate(unit: str, function: str, inputs: dict[str, float], width: str) -> tuple:
    """Evaluate independently with the same public error-name policy as route O."""
    oracle = RoundedDomain(unit, width)
    try:
        return "ok", getattr(oracle, function)(**inputs)
    except model.OracleError as error:
        name = error.name
        if name not in inputs:
            name = model.MOISTURE_INPUT.get(function)
            if error.name != "hum_ratio" or name is None:
                message = f"{function}: unexpected inner error {error.name}"
                raise RuntimeError(message) from error
        return "error", error.kind, name
