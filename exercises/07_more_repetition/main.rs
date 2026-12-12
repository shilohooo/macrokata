////////// DO NOT CHANGE BELOW HERE /////////
use std::collections::HashMap;

fn print_hashmap(hashmap: &HashMap<&str, &str>) {
    println!("{hashmap:#?}");
}
////////// DO NOT CHANGE ABOVE HERE /////////

// TODO: create `hashmap!()` macro.
macro_rules! hashmap {
    ($($key:literal => $val:expr,)*) => {
        // 放大括号里面将它变成一个表达式，这样才能赋值
        // let my_hashmap = hashmap!(...);
        // 不然会变成 let my_hashmap = let mut map = HashMap::new();
        // 宏展开之后编译不通过
        {
            let mut map = HashMap::new();
            $( map.insert($key, $val); )*
            map
        }
    };
}

////////// DO NOT CHANGE BELOW HERE /////////

fn main() {
    let value = "my_string";
    let my_hashmap = hashmap!(
        "hash" => "map",
        "Key" => value,
    );

    print_hashmap(&my_hashmap);
}
