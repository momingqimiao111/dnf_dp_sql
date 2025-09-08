use mlua::prelude::LuaResult;
use mlua::{IntoLua, Lua, UserData, UserDataMethods};
use mysql::prelude::Queryable;
use mysql::Row;

struct SqlClient {
    conn: mysql::PooledConn,
}

#[derive(Debug)]
struct UserConfig {
    id: i32,
    acc_id: Option<i32>,
    charac_no: Option<i32>,
    decompose_type: Option<i32>,
}

impl IntoLua for UserConfig {
    fn into_lua(self, lua: &mlua::Lua) -> LuaResult<mlua::Value> {
        let table = lua.create_table()?;
        table.set("id", self.id)?;
        table.set("acc_id", self.acc_id)?;
        table.set("charac_no", self.charac_no)?;
        table.set("decompose_type", self.decompose_type)?;
        Ok(mlua::Value::Table(table))
    }
}

impl UserData for SqlClient {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        // 添加 默认执行方法
        methods.add_method_mut("exec", |_, this, sql: String| {
            let result = this.conn.exec_drop(sql, ());
            match result {
                Ok(_) => {
                    Ok(0)
                }
                Err(_) => {
                    Ok(-1)
                }
            }
        });
        // 添加Userconfig的相关方法
        //根据charac_no查询
        methods.add_method_mut("queryUserConfigByNo", |_, this, no: i32| {
            let sql = format!("select * from user_config where charac_no = {}", no);
            let result: Vec<UserConfig> = this.conn.query_map(sql, |(id, acc_id, charac_no, decompose_type)| UserConfig {id, acc_id, charac_no, decompose_type}).unwrap();
            return if result.len() == 0 {
                Ok(None)
            } else {
                let first = result.into_iter().next();
                Ok(first)
            }
        });
        // 查询返回数字
        methods.add_method_mut("query_num", |_, this, sql: String| {
            let result:Option<i32> = this.conn.query_first(sql).unwrap();
            Ok(result)
        });
        // 查询返回字符串
        methods.add_method_mut("query_str", |_, this, sql: String| {
            let result:Option<String> = this.conn.query_first(sql).unwrap();
            Ok(result)
        });
        //查询返回table
        methods.add_method_mut("query_table", |lua, this, sql: String| {
            let result:Option<Row> = this.conn.query_first(sql).unwrap();
            if let Some (row) = result {
                //创建lua表
                let table = lua.create_table()?;
                for colum in row.columns_ref() {
                    let name = colum.name_str().to_string();
                    let value = &row[colum.name_str().as_ref()];
                    let value = match value {
                        mysql::Value::NULL => mlua::Value::Nil,
                        mysql::Value::Bytes(bytes) => {
                            match String::from_utf8(bytes.clone()) {
                                Ok(s) => s.into_lua(lua)?,
                                Err(_) => mlua::Value::Nil,
                            }
                        },
                        mysql::Value::Int(int) => (*int).into_lua(lua)?,
                        mysql::Value::UInt(uint) => (*uint as i64).into_lua(lua)?,
                        mysql::Value::Float(float) => (*float).into_lua(lua)?,
                        mysql::Value::Double(double) => (*double).into_lua(lua)?,
                        mysql::Value::Date(y,m,d,h,m2,s,_) => {
                            let date = format!("{}-{}-{} {}:{}:{}", y, m, d, h, m2, s);
                            date.into_lua(lua)?
                        },
                        _=> mlua::Value::Nil
                    };
                    let name = name.into_lua(lua)?;
                    table.set(name, value)?;
                }
                return Ok(Some(table));

            } else {
                return Ok(None);
            }
        })
    }

}

fn connect(_: &Lua,url:String)->LuaResult<SqlClient> {
    let pool = mysql::Pool::new(url.as_str()).unwrap();
    let conn = pool.get_conn();
    match conn {
        Ok(conn) => {
            Ok(SqlClient {
                conn,
            })
        }
        Err(msg) => {
            Err(mlua::Error::RuntimeError(msg.to_string()))
        }
    }
}

#[mlua::lua_module]
fn rust_sql(lua: &Lua)-> LuaResult<mlua::Table> {
    let table = lua.create_table()?;
    table.set("connect", lua.create_function(connect)?)?;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use mysql::{Pool, Row};
    use super::*;
    #[test]
    fn test() {
        let url = "mysql://game:uu5!^%jg@192.168.200.131:3306/frida";
        let pool = Pool::new(url).unwrap();
        let mut conn = pool.get_conn().unwrap();
        let first:Option<Row> = conn.query_first("select * from user_config where charac_no = 1").unwrap();
        println!("{:?}", first);
        if let Some(row) = first {
             for colum in row.columns_ref() {
                 println!("{}", colum.name_str().as_ref());
                 println!("{:?}", &row[colum.name_str().as_ref()]);
                 println!("{:?}", colum.column_type());
             }
        }
    }
}



