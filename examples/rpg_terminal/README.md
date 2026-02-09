# Retro RPG Terminal (multi-file useful Lametta app)

A practical CLI to manage RPG loot, quest completions, and guild status with persistent files.

## Commands
- `/loot` add item drops by item id + amount
- `/quest` mark quest completion (quest rewards are reflected in `/status`)
- `/gold` add arbitrary signed gold transaction
- `/inv` show inventory counts + computed value
- `/quests` show quest completion counters
- `/status` show guild snapshot (gold/rank/renown)
- `/report` write `out/rpg_report.txt`
- `/help`, `/exit`

## Run
```bash
cargo run --bin lametta-rs -- examples/rpg_terminal/main.lmt out/src/generated.rs
rustc out/src/generated.rs -o out/generated_bin
./out/generated_bin
```

## Quick scripted demo
```bash
printf '/loot\n1\n2\n/quest\n2\n/gold\n-15\n/inv\n/quests\n/status\n/report\n/exit\n' | ./out/generated_bin
```
