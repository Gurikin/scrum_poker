docker stop $(docker ps -a --filter name=pg* -q) &&
docker rm $(docker ps -a --filter name=pg* -q) -v &&
docker volume rm $(docker volume list --filter name=pg* -q)
