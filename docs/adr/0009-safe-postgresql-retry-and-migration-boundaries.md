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
SQLx subscribes in a dedicated one-connection pool's connection initialization
callback, before handing the socket to `PgListener`. Cancellation during
subscription drops the socket. The pool inherits PostgreSQL connection options
and the acquisition timeout. Listener sessions obtain session defaults from
those options. Closing the supplied worker pool ends the listener stream.
Startup errors before shutdown still propagate through the worker error path.

Upstream [#671](https://github.com/graphile/worker/pull/671) rejects several
characters in configured schema names. Rust retains PostgreSQL identifier
quoting and rejects the `$$` delimiter used by its packaged function bodies
before migrating. The same guard protects direct revision execution. Existing migrations and the PostgreSQL 12 minimum are preserved.
