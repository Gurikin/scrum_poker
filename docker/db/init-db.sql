-- Role, database & grants
CREATE ROLE testUser WITH LOGIN PASSWORD 'testPass';
GRANT ALL PRIVILEGES ON DATABASE scrum_pocker_db TO testUser;