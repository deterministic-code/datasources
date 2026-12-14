export PROVIDER=mysql
export DATASOURCE_URL="${MYSQL_URL:-mysql://ds:ds@mysql:3306/datasources}"
datasources setup --yes --languages rust "$@" mysql
datasources generate all --dialect rust --input ./deterministic --stored-procedures
PERF_ROWS="${PERF_ROWS:-25000}" cargo run --release --bin perf
export PROVIDER=postgres
export DATASOURCE_URL="${POSTGRES_URL:-postgres://ds:ds@postgres:5432/datasources}"
datasources setup --yes --languages rust "$@" postgres
datasources generate all --dialect rust --input ./deterministic --stored-procedures
PERF_ROWS="${PERF_ROWS:-25000}" cargo run --release --bin perf
