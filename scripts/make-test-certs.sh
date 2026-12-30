#!/usr/bin/env bash
# Usage: scripts/make-test-certs.sh   (normally via `make apple-project`)
# Writes the TLS fixtures of the sender tests to apple/pentaTests/Fixtures/tls:
#   root.cer   a test root; trust it with `xcrun simctl keychain booted add-root-cert`
#   server.p12 its leaf for localhost and 127.0.0.1 (serverAuth), password "penta"
#   server.pem, server.key  the same for `rclone serve webdav --cert --key`
#   stranger.p12 a self-signed certificate nobody vouches for
# Git-ignored. Valid for 30 days, regenerated once they are 20 days old: Apple's
# trust evaluation refuses a longer-lived server certificate, unless its root is
# in the Device's own trust store, which a test's anchors are not.
set -euo pipefail
dir="$(dirname "$0")/../apple/pentaTests/Fixtures/tls"
mkdir -p "$dir"
cd "$dir"
if [ -n "$(find root.cer -mtime -20 2>/dev/null)" ] && [ -f stranger.p12 ]; then exit 0; fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# openssl 3 writes PKCS#12 the Security framework can't read unless legacy.
p12=(-passout pass:penta -certpbe PBE-SHA1-3DES -keypbe PBE-SHA1-3DES -macalg sha1)
san='subjectAltName=DNS:localhost,IP:127.0.0.1'
ext="$san
extendedKeyUsage=serverAuth
basicConstraints=CA:FALSE"

openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 30 \
  -subj "/CN=Penta Test Root" -addext basicConstraints=critical,CA:TRUE \
  -addext keyUsage=critical,keyCertSign -keyout "$tmp/root.key" -out "$tmp/root.pem"
openssl x509 -in "$tmp/root.pem" -outform der -out root.cer

openssl req -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -subj "/CN=localhost" \
  -keyout "$tmp/leaf.key" -out "$tmp/leaf.csr"
openssl x509 -req -in "$tmp/leaf.csr" -CA "$tmp/root.pem" -CAkey "$tmp/root.key" -CAcreateserial \
  -days 30 -extfile <(echo "$ext") -out "$tmp/leaf.pem"
openssl pkcs12 -export -inkey "$tmp/leaf.key" -in "$tmp/leaf.pem" "${p12[@]}" -out server.p12
cp "$tmp/leaf.pem" server.pem
cp "$tmp/leaf.key" server.key

openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 30 \
  -subj "/CN=localhost" -addext "$san" -addext extendedKeyUsage=serverAuth \
  -keyout "$tmp/stranger.key" -out "$tmp/stranger.pem"
openssl pkcs12 -export -inkey "$tmp/stranger.key" -in "$tmp/stranger.pem" "${p12[@]}" -out stranger.p12
