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

Revision 23 adds a per-job generation that advances when PostgreSQL assigns
a lock. Failure writes match the job ID, worker ID and generation. An
administrator can change attempts, max attempts or run time without changing
ownership. The running handler can still release its job and named queue.
A replay from an earlier claim cannot affect the current claim even if
rescheduling reset the attempts and the two claims share the same timestamp.
The statement releases only queues associated with changed rows. Batched SQL
returns the input positions of those rows and workers use them to emit hooks
and queue wakeups for persisted failures.

A batched failure also stores a random batch identifier and the input position
in `last_failure_receipt` on each changed row. On an error the query helper
checks for receipts from this operation. This can recover a lost acknowledgment
without replaying the write or counting an unrelated stale request as a
success. Only matching receipts count. An unconfirmed batch still uses the
existing guarded per-job fallback. Observer delivery remains best effort when
the database stays unreachable, the row is deleted or a later batch overwrites
the receipt before confirmation.

Revision 23 is breaking because it changes the row type returned by prepared
`RETURNING *` statements. A session that prepared the old result shape can
receive SQLSTATE `0A000` after the migration. Drain workers before upgrading
and reopen the pools before resuming work.

Revision 23 initializes existing rows at generation zero and preserves their
locks and the retirement markers from revision 22. A pre-upgrade snapshot
without a generation can use the attempt check for a generation-zero row.
Once a row has been claimed on revision 23, a failure needs the generation
returned by the claim. Existing Local Queue return coordination continues to
cover its own retries.

Upstream [#668](https://github.com/graphile/worker/pull/668) makes Node client
release idempotent while LISTEN is in flight. The Rust runner selects shutdown
during initial subscription. Tokio-postgres owns each connection task through
a join set and cancellation closes the socket, including during reconnect.

The worker checks for shutdown before starting LISTEN. A driver opts into
cancellation through `DatabaseDriver::can_cancel_listen` if dropping its
startup future also releases its resources. Tokio-postgres opts in. Other
drivers finish an in-flight subscription before the worker returns. If
shutdown won the race, a late LISTEN error is consumed and the worker stops.

SQLx 0.9.1 owns its connection inside `PgListener`. Its destructor spawns
an UNLISTEN query that waits for any pending response. SQLx exposes no
way to discard that lease directly or to turn a close-on-drop lease into
a listener. The runner consequently drains SQLx startup. A server that
stalls indefinitely can delay shutdown. The worker uses one lease from
the supplied pool for the entire subscription. This preserves application
callbacks, physical connection limits and server errors. There is no
intermediate release that could lose a channel or replace the session.
SQLx also owns reconnection and resubscription.

Immediate cancellation of SQLx startup is deferred until the driver offers
an abortable subscription or direct transfer of a checked-out lease. A child
pool experiment failed the minimum-refill and callback-reset requirements.
The stalled-response test for that experiment is preserved with the audit
evidence. The direct driver tests cover the physical connection limit,
both reset timings, invalid channels and resubscription after socket loss.

Upstream [#671](https://github.com/graphile/worker/pull/671) rejects several
characters in configured schema names. Rust retains PostgreSQL identifier
quoting and rejects the `$$` delimiter used by its packaged function bodies
before migrating. The same guard protects direct revision execution. Existing migrations and the PostgreSQL 12 minimum are preserved.
