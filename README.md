# Scrum Poker
The simple application for a grooming activity

## Backend

### Build
If not have yet:
```bash
cd ./docker &&
sudo chown +x start_pg_container.sh &&
./start_pg_container.sh &&
cd ../scrum_poker_db &&
cargo sqlx migrate run &&
cd ../
```

Than build cargo application
```bash
cargo build # optional --release
```

### Run
If not have yet:
```bash
cd ./docker &&
sudo chown +x start_pg_container.sh &&
./start_pg_container.sh &&
cd ../scrum_poker_db &&
cargo sqlx migrate run &&
cd ../
```

Than run cargo application
```bash
cargo run
```

---

## Frontend

### Run
```bash
cd front/scrum-poker-app &&
npm install &&
npm start
```