#!/bin/sh
# Запуск MCP-сервера в режиме stdio: адрес базы берётся из файла окружения, а не из конфига клиента.
set -eu
ENV_FILE="${EESTI_ENV_FILE:-.env}"
if [ -f "$ENV_FILE" ]; then
  set -a
  . "$ENV_FILE"
  set +a
fi
exec "${EESTI_MCP_BIN:-eesti-trainer-mcp}" "$@"
