#!/bin/sh
# Запуск MCP-сервера для Claude: адрес базы берётся из /etc/eesti-trainer.env, в конфиг Claude он не попадает.
set -a
. /etc/eesti-trainer.env
set +a
exec /srv/rust_global_target/release/eesti-trainer-mcp
