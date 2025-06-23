CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

create table if not exists room (
	room_id	        uuid    not null primary key DEFAULT uuid_generate_v4(),
	room_data       jsonb   not null
);