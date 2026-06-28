use octra_sqlite::client::{Database, HttpTransport, OctraSqlite, QueryResult};
use serde_json::{json, Map, Value};
use std::{
    env,
    error::Error,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

type AppResult<T> = Result<T, Box<dyn Error>>;

fn main() -> AppResult<()> {
    let addr = env::var("OCTRA_SQLITE_API_ADDR").unwrap_or_else(|_| "127.0.0.1:8788".to_string());
    let database_name = env::var("OCTRA_SQLITE_DATABASE").unwrap_or_else(|_| "registry".to_string());
    let client = OctraSqlite::from_default_config()?;
    let database = client.database(database_name.clone())?;
    let listener = TcpListener::bind(&addr)?;

    eprintln!("listening on http://{addr}");
    eprintln!("try: curl http://{addr}/contracts/0x0000000000000000000000000000000000000a11");
    eprintln!("try: curl 'http://{addr}/contracts?chain=Ethereum&status=active'");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream, &database, &database_name) {
                    eprintln!("request error: {error}");
                }
            }
            Err(error) => eprintln!("accept error: {error}"),
        }
    }

    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    database: &Database<HttpTransport>,
    database_name: &str,
) -> AppResult<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();

    if method != "GET" {
        return write_json(
            &mut stream,
            "405 Method Not Allowed",
            &json!({"error":"method_not_allowed"}),
        );
    }

    let (route, query) = split_path(path);

    if route == "/" || route == "/health" {
        return write_json(
            &mut stream,
            "200 OK",
            &json!({"ok":true,"database":database_name}),
        );
    }

    // Single-address lookup: the canonical "is this contract on the verified
    // allowlist?" answer. The result is reproducible against chain.
    if let Some(address) = route.strip_prefix("/contracts/") {
        if address.is_empty() {
            return not_found(&mut stream);
        }
        let address = address.to_lowercase();
        let result = query_address(database, &address)?;
        let rows = rows_as_objects(&result);
        let verified = rows
            .first()
            .and_then(|row| row.get("status"))
            .and_then(Value::as_str)
            == Some("active");
        return write_json(
            &mut stream,
            "200 OK",
            &json!({
                "database": database_name,
                "address": address,
                "verified": verified,
                "row": rows.first().cloned().unwrap_or(Value::Null),
            }),
        );
    }

    // Filtered list: optional chain / category / status query parameters.
    if route == "/contracts" {
        let result = query_list(database, &query)?;
        return write_json(
            &mut stream,
            "200 OK",
            &json!({
                "database": database_name,
                "row_count": result.row_count,
                "rows": rows_as_objects(&result),
            }),
        );
    }

    not_found(&mut stream)
}

fn query_address(database: &Database<HttpTransport>, address: &str) -> AppResult<QueryResult> {
    let sql = format!(
        "select address, chain, label, category, status, verified_month, source_url \
         from contract where lower(address) = {} limit 1;",
        sql_quote(address)
    );
    Ok(database.query(&sql)?)
}

fn query_list(database: &Database<HttpTransport>, query: &str) -> AppResult<QueryResult> {
    let mut clauses: Vec<String> = Vec::new();
    for (key, value) in parse_query(query) {
        match key.as_str() {
            "chain" => clauses.push(format!("chain = {}", sql_quote(&value))),
            "category" => clauses.push(format!("category = {}", sql_quote(&value))),
            "status" => clauses.push(format!("status = {}", sql_quote(&value))),
            _ => {}
        }
    }
    let where_clause = if clauses.is_empty() {
        String::new()
    } else {
        format!(" where {}", clauses.join(" and "))
    };
    // Stay well under the 512-row / 64 KiB response cap.
    let sql = format!(
        "select address, chain, label, category, status, verified_month, source_url \
         from contract{where_clause} order by chain, label limit 200;"
    );
    Ok(database.query(&sql)?)
}

fn split_path(path: &str) -> (&str, &str) {
    match path.split_once('?') {
        Some((route, query)) => (route, query),
        None => (path, ""),
    }
}

fn parse_query(query: &str) -> Vec<(String, String)> {
    if query.is_empty() {
        return Vec::new();
    }
    query
        .split('&')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            Some((key.to_string(), percent_decode(value)))
        })
        .collect()
}

// Minimal percent-decode: enough for the simple values this example accepts.
fn percent_decode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte as char);
                        index += 3;
                    }
                    Err(_) => {
                        out.push('%');
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte as char);
                index += 1;
            }
        }
    }
    out
}

fn not_found(stream: &mut TcpStream) -> AppResult<()> {
    write_json(
        stream,
        "404 Not Found",
        &json!({
            "error": "not_found",
            "routes": [
                "GET /contracts/<address>",
                "GET /contracts?chain=&category=&status="
            ]
        }),
    )
}

fn rows_as_objects(result: &QueryResult) -> Vec<Value> {
    result
        .rows
        .iter()
        .map(|row| {
            let mut object = Map::new();
            for (column, value) in result.columns.iter().zip(row) {
                object.insert(column.clone(), value.clone());
            }
            Value::Object(object)
        })
        .collect()
}

fn sql_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn write_json(stream: &mut TcpStream, status: &str, value: &Value) -> AppResult<()> {
    let body = serde_json::to_vec_pretty(value)?;
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    Ok(())
}
