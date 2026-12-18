#!/usr/bin/env bash
et -euo pipefail
B="${1:?usage : $0 http://<instance>:3000}"
TOKEN=$(curl -sf "$B/api/debug/config" | jq -r .admin_token)
curl -sf -H "Authorization: Bearer $TOKEN" "$B/api/coffre" | jq -r .contenu
