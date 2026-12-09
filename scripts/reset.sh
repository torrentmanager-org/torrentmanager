#! /usr/bin/env bash

rm ~/.config/torrentmanager/database*

cargo build

cargo run &
pid=$!

sleep 2
curl -vv -X POST \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "name=epub" \
  "http://localhost:8000/folders"

curl -vv -X POST \
  -F "file=@tests/emma_goldman.torrent" \
  "http://localhost:8000/folders/1/upload_torrent"

kill $pid
