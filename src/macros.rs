#[cfg(debug_assertions)]
#[macro_export]
macro_rules! easy_dbg {
    ($e:expr $(,)?) => {{
        eprint!("[{}:{}] ", line!(), column!());
        let arg = $e;
        eprintln!("{} = {:?}, ", stringify!($e), arg);
        arg
    }};
    ($($e:expr),* $(,)?) => {{
        eprint!("[{}:{}] ", line!(), column!());
        let args = ($({
            let arg = $e;
            eprint!("{} = {:?}, ", stringify!($e), arg);
            arg
        }),*);
        eprintln!();
        args
    }};
}
#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! easy_dbg {
    ($e:expr $(,)?) => {{
        let arg = $e;
        arg
    }};
    ($($e:expr),* $(,)?) => {{
        let args = ($($e),*);
        args
    }};
}

#[macro_export]
macro_rules! min {
    ($l:expr $(,)?) => { $l };
    ($l:expr, $($other:expr),+ $(,)?) => { std::cmp::min($l, min!($($other),*)) };
}
#[macro_export]
macro_rules! max {
    ($l:expr $(,)?) => { $l };
    ($l:expr, $($other:expr),+ $(,)?) => { std::cmp::max($l, max!($($other),*)) };
}

#[macro_export]
macro_rules! println_exit {
    ($($arg:tt)*) => {
        {
            println!($($arg)*);
            std::process::exit(0)
        }
    };
}
#[macro_export]
macro_rules! all_eq {
    ($val:expr, $($vals:expr),*) => {
        $($val == $vals)&&*
    };
}
#[macro_export]
macro_rules! multi_vec {
    [$val:expr; $len:expr] => {
        vec![$val; $len]
    };
    [$val:expr; $len:expr, $($lens:expr),+] => {
        vec![multi_vec![$val; $($lens),+]; $len]
    };
}
#[macro_export]
macro_rules! array {
    [$($val:expr),* $(,)?] => {
        [$($val),*]
    };
    [$val:expr; $len:expr] => {
        std::array::from_fn::<_, $len, _>(|_| $val.clone())
    };
}
#[macro_export]
macro_rules! multi_array {
    [$val:expr; $len:expr] => {
        array![$val; $len]
    };
    [$val:expr; $len:expr, $($lens:expr),+] => {
        array![multi_array![$val; $($lens),+]; $len]
    };
}
#[macro_export]
macro_rules! vec_deque {
    ($elem:expr; $len:expr) => {
        std::collections::VecDeque::from(vec![$elem; $len])
    };
    ($($elem:expr),* $(,)?) => {
        std::collections::VecDeque::from([$($elem),*])
    }
}
#[macro_export]
macro_rules! cmp {
    ($_:tt) => { true };
    ($_0:tt, $_1:tt) => { true };
    ($l1:tt, $l2:tt $op:tt $r:tt $($others:tt)*) => {
        $l1 $op $r && $l2 $op $r && cmp!($r $($others)*)
    };
    ($l:tt $op:tt $r1:tt, $r2:tt $($others:tt)*) => {
        $l $op $r1 && $l $op $r2 && cmp!($r1, $r2 $($others)*)
    };
    ($l:tt $op:tt $r:tt $($others:tt)*) => {
        $l $op $r && cmp!($r $($others)*)
    };
}
#[macro_export]
macro_rules! option_and_tuple {
    ($($opt:expr),* $(,)?) => {
        (|| Some(($($opt?),*)))()
    };
}
#[macro_export]
macro_rules! swap {
    ($l:expr, $r:expr) => {
        ($l, $r) = ($r, $l)
    };
}
#[macro_export]
macro_rules! branch {
    (
        $cond0:expr => $exp0:expr,
        $($cond:expr => $exp:expr,)*
        else => $else:expr $(,)?
    ) => {
        if $cond0 { $exp0 }
        $(else if $cond { $exp })*
        else { $else }
    };
}

#[macro_export]
macro_rules! break_if {
    ($cond:expr $(, $label:lifetime)?) => {
        if $cond {
            break $($label)?;
        }
    };
}

#[macro_export]
macro_rules! continue_if {
    ($cond:expr $(, $label:lifetime)?) => {
        if $cond {
            continue $($label)?;
        }
    };
}

#[macro_export]
macro_rules! unwrap_or_break {
    ($op:expr) => {
        match $op {
            Some(inner) => inner,
            None => break,
        }
    };
}
#[macro_export]
macro_rules! unwrap_or_continue {
    ($op:expr) => {
        match $op {
            Some(inner) => inner,
            None => continue,
        }
    };
}
