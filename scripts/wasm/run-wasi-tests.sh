#!/usr/bin/env bash
# Same six WASI coverage gaps as #295. Native CI continues to run every test.
# Linux x86_64 developer/CI tool; the guest gets no preopens or forwarded env.
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(uname -sm)" = 'Linux x86_64'
runtime_dir=$(mktemp -d)
trap 'rm -rf "$runtime_dir"' EXIT
git rev-parse HEAD
rustc +1.100.1 -Vv
cargo +1.100.1 -V
curl --fail --location --retry 3 https://github.com/bytecodealliance/wasmtime/releases/download/v48.0.11/wasmtime-v48.0.11-x86_64-linux.tar.xz -o "${runtime_dir}/wasmtime.tar.xz"
printf '%s  %s\n' '662d75719d9619feb70f4b365592c195dc9f62adf9707d4c7f10b0feac938192' "${runtime_dir}/wasmtime.tar.xz" | sha256sum --check
mkdir -p "${runtime_dir}/wasmtime-bin"
tar -xJf "${runtime_dir}/wasmtime.tar.xz" --strip-components=1 -C "${runtime_dir}/wasmtime-bin" wasmtime-v48.0.11-x86_64-linux/wasmtime
"${runtime_dir}/wasmtime-bin/wasmtime" --version
export CARGO_TARGET_WASM32_WASIP1_RUNNER="${runtime_dir}/wasmtime-bin/wasmtime run"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
wasi_tests=(--test '*' -- --test-threads=1 --exact
  --skip checksum_private_actual_source_has_zero_allocation_and_enforces_exclusive_live_loans
  --skip replay_actual_source_zero_allocations_preserves_errors_and_progress
  --skip replay_whole_paged_adapter_has_zero_allocations_after_reader_teardown
  --skip threads_share_one_ledger_with_one_lock_covering_each_whole_admission
  --skip allocation_oracle_observes_alloc_and_realloc_and_stays_thread_local
  --skip public_core_host::allocator::all_allocator_entry_points_and_realloc_only_defects_are_visible)
cargo +1.100.1 test --locked -p irig106-tmats --target wasm32-wasip1 "${wasi_tests[@]}"
cargo +1.100.1 test --locked -p irig106-tmats --target wasm32-wasip1 --no-default-features --features std "${wasi_tests[@]}"
