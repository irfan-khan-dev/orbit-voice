#!/bin/sh
# Gets the voice engine's weights (64.5 MB, Apache-2.0, made by Gradium) and checks that the file is the right one.
set -e; cd "$(dirname "$0")"; mkdir -p model
curl -fL -o model/phonon.part https://huggingface.co/gradium/phonon-31m-en/resolve/a924866d9e6e2ad91fc3c797d3ef28587f021026/model.q8.gguf
echo "a7d9aad2cd6dc66473f24a08bc6d2939030ef4d751ef82349361fbef3272dbae  model/phonon.part" | (sha256sum -c - 2>/dev/null || shasum -a 256 -c -)
mv model/phonon.part model/phonon.gguf
