#!/bin/bash
set -e

SERVER_DIR="${SERVER_DIR:-$(pwd)/servers/$SERVER_ID}"
SERVER_PORT="${SERVER_PORT:-28015}"
QUERY_PORT="${QUERY_PORT:-28017}"
RCON_PORT="${RCON_PORT:-28016}"
APP_PORT="${APP_PORT:-28082}"
RCON_PASSWORD="${RCON_PASSWORD:-changeme}"
SERVER_HOSTNAME="${SERVER_HOSTNAME:-My Rust Server}"
MAX_PLAYERS="${MAX_PLAYERS:-10}"
WORLD_SIZE="${WORLD_SIZE:-4000}"
SEED="${SEED:-1234}"

mkdir -p "$SERVER_DIR"

steamcmd +force_install_dir "$SERVER_DIR" +login anonymous +app_update 258550 validate +quit

cd "$SERVER_DIR"
export LD_LIBRARY_PATH="$SERVER_DIR/RustDedicated_Data/Plugins/x86_64:$LD_LIBRARY_PATH"

exec ./RustDedicated \
  -batchmode \
  -nographics \
  -logfile \
  +server.port "$SERVER_PORT" \
  +server.queryport "$QUERY_PORT" \
  +server.level "Procedural Map" \
  +server.seed "$SEED" \
  +server.worldsize "$WORLD_SIZE" \
  +server.maxplayers "$MAX_PLAYERS" \
  +server.hostname "$SERVER_HOSTNAME" \
  +server.identity "rust" \
  +rcon.port "$RCON_PORT" \
  +rcon.password "$RCON_PASSWORD" \
  +rcon.web 1 \
  +app.port "$APP_PORT"