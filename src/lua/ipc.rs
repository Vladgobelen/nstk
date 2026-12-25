//! Синхронный IPC-запрос по Unix-сокету для Lua (`ipc_request(sock_path, payload)`).

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use mlua::{Lua, Table, Value};

pub fn install(lua: &Lua, globals: &Table) -> mlua::Result<()> {
    let ipc_fn = lua.create_function(|lua, (sock_path, payload): (String, String)| {
        let Ok(mut stream) = UnixStream::connect(&sock_path) else {
            return Ok(Value::Nil);
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(80)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(80)));

        let mut msg = payload;
        if !msg.ends_with('\n') {
            msg.push('\n');
        }
        if stream.write_all(msg.as_bytes()).is_err() {
            return Ok(Value::Nil);
        }

        let mut reply = String::new();
        let mut reader = BufReader::new(stream);
        match reader.read_line(&mut reply) {
            Ok(n) if n > 0 => Ok(Value::String(lua.create_string(reply.trim_end())?)),
            _ => Ok(Value::Nil),
        }
    })?;
    globals.set("ipc_request", ipc_fn)?;
    Ok(())
}
