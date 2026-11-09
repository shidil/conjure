# Cost ledger

Every real-model run (evals, judge calibration, agent runs during QA and spikes) gets a row before the run (estimate) and after it (actual). Offline and replayed runs cost nothing and are not logged. Subscription logins don't report USD; log quota used instead (`claude` reports `total_cost_usd`; `codex` reports tokens only).

**Cap (set by the owner):** _not set yet_. No real-model run starts until a cap is set. A run whose estimate plus the running total would exceed the cap needs the owner's approval first.

| Date | Slice | What ran | Model / CLI | Estimate (USD or quota) | Actual (USD or quota) | Running total | Notes |
|---|---|---|---|---|---|---|---|
