# agentir

An agent-neutral model of where an agent session stands, with adapters from harness-native status signals.

- `cargo run -- schema` prints the JSON Schema of a listed session.
- `cargo run -- check-live` reads live sessions as JSON from stdin and says where one is not spelled as agentir spells it.
- `cargo run -- observe-registry <dir>` lists the sessions recorded in a session registry directory.
