# HTTP boundary reference notes

## Handler responsibilities

A handler should be a thin adapter: extract typed input, enforce authentication/authorization at the correct boundary, validate the request, call an application operation, and translate its result into a stable response contract. Do not put domain workflows or long-running blocking work in the handler.

## Error mapping

Keep internal errors richer than public errors. For example, a duplicate database key may map to a domain conflict, while a connection failure maps to a generic service-unavailable/internal error according to the API contract. Do not return raw driver messages, SQL text, stack traces, or secrets. Include a request/correlation ID for support.

## Endpoint review

Check body limits, query limits, request/downstream deadlines, cancellation, authn, resource-level authz, idempotency, stable status codes, tracing, rate limiting and OpenAPI accuracy. CORS is not authentication. A valid token does not prove access to a specific object.

See the [Axum example](../../../references/code-examples/axum-http-api/README.md) and [framework decision guide](../../../references/decision-guides/backend-framework-selection.md).
