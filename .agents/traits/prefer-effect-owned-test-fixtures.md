---
name: prefer-effect-owned-test-fixtures
subject: Tests of Effect-managed services.
requirement: Keep the service under test and its adapters real. Provide a test
  layer at the external boundary, such as HttpClient or FileSystem. Script
  responses and inspect requests instead of rebuilding the remote system.
  Use scopes, fibers and Effect synchronization for work the test owns.
  Keep Promise and AbortSignal at boundaries that require them or whose
  behavior the test verifies.
purpose: Exercise the actual codecs, error handling and cancellation paths
  without depending on an external system.
---
To verify Fetch cancellation, keep FetchHttpClient.layer and inject a fake FetchHttpClient.Fetch beneath it. The fake can expose a Queue of requests and a Deferred reply for each request. Observe the adapter’s AbortSignal; do not create a second cancellation path. For UI-only behavior, inject HttpClient directly if the Fetch adapter is not under test.