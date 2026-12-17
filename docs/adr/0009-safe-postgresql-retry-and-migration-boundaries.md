# PostgreSQL retry and migration boundaries

Upstream [#669](https://github.com/graphile/worker/pull/669) adds retry
classification for database restarts and protects failure writes from a replay
after the same pool claims the next attempt. [#673](https://github.com/graphile/worker/pull/673)
restores retries and clears backpressure in the Node batch loop.

Rust extends its opt-in pooled policy from ADR 0005 to cover lock unavailability,
server connection-establishment failures, exhausted connection slots and typed
connection errors during acquisition. SQLx and tokio-postgres mark shutdown and
idle-timeout errors from acquisition before any caller SQL could have been sent.
Both drivers can receive a lost connection after PostgreSQL commits. Retrying
such a pooled write can duplicate an enqueue, claim, or administrative operation,
so the policy returns ambiguous execution failures to the caller. Rust's
standard I/O error classification has no portable temporary DNS category.
Batchers use bounded channels and apply the configured policy when persisting a
batch. Failure batches retain per-job fallback after exhausting that policy.

Both single and batched worker failure SQL match the job ID, worker ID and
attempt number. A stale failure from an earlier attempt leaves the newer
attempt's error, payload, schedule and ownership intact. Keyed replacement or
removal can exhaust a running job without changing its schedule or ownership.
The same owner may release that exhausted row after the key is cleared when
the scheduled time still matches the keyed claim. An earlier failure already
moved that time forward before another attempt could claim the job. The
named-queue statement releases its queue only from rows changed by the guarded
update in the same statement. The worker emits hooks and wakeups only for
persisted failures. Batched SQL returns the input positions of changed rows
so a skipped request in a mixed batch cannot produce either side effect.

An attempt number is a guard against ordinary reclaim after
failure. Administrative attempt resets and explicit job returns can reuse an
attempt number, so it is insufficient as a general claim identifier. Existing
Local Queue return coordination continues to cover its own retries.

Upstream [#668](https://github.com/graphile/worker/pull/668) makes Node client
release idempotent while LISTEN is in flight. Rust drivers own their listener
resources; the runner now selects shutdown before a pending initial
subscription. Listener setup can be cancelled by dropping the future. Startup
errors before shutdown still propagate through the existing worker error path.

Upstream [#671](https://github.com/graphile/worker/pull/671) rejects several
characters in configured schema names. Rust retains PostgreSQL identifier
quoting and rejects the `$$` delimiter used by its packaged function bodies
before migrating. The same guard protects direct revision execution. Existing
migration files, revision numbers, PostgreSQL compatibility and MIT attribution
are preserved.
