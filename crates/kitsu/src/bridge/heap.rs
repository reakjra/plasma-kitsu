#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Heap = super::HeapRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn trim(self: &Heap);
    }
}

use libc::{M_ARENA_MAX, malloc_trim, mallopt};

const ARENAS: i32 = 2;

#[derive(Default)]
pub struct HeapRust;

impl qobject::Heap {
    fn trim(&self) {
        unsafe { malloc_trim(0) };
    }
}

pub fn limit_arenas() {
    unsafe { mallopt(M_ARENA_MAX, ARENAS) };
}
