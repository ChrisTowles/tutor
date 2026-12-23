default:
    @just --list

# Build tutor and tutor-station (release, in the container); tutor deploys the station binary from beside itself
build:
    ./tools/cargo.sh build --release

# Run the tests, in the container
test:
    ./tools/cargo.sh test --release

# Follow today's event log on this PC
events:
    tail -n 50 -F ~/.local/share/tutor/telemetry/events-$(date -u +%F).jsonl | jq -c 'del(."service.version", ."process.pid", ."host.name", .kind)'

# Build, then start the tutor window
run *args: build
    ./target/release/tutor {{args}}
