#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD="${BUILD:-${ROOT}/build}"
LOG="${BUILD}/boot-test.log"

mkdir -p "${BUILD}"
rm -f "${LOG}"

(
    sleep 8
    printf 'uname\nmem\n'
    sleep 2
) | timeout 30 env BUILD="${BUILD}" HEADLESS=1 "${ROOT}/scripts/qemu.sh" >"${LOG}" 2>&1 || true

if ! grep -q "phronix kernel 0.1.0" "${LOG}"; then
    echo "the kernel did not start" >&2
    tail -20 "${LOG}" >&2
    exit 1
fi

if ! grep -q "Phronix phronix 0.1.0 x86_64" "${LOG}"; then
    echo "the shell did not answer uname" >&2
    tail -20 "${LOG}" >&2
    exit 1
fi

if ! grep -q "memory:" "${LOG}"; then
    echo "the memory report is missing" >&2
    tail -20 "${LOG}" >&2
    exit 1
fi

echo "boot test passed"
