pub const DEFAULT_VALUE: usize = 42;

pub struct MyStruct<const N: usize = DEFAULT_VALUE> {
    elements: [u32; N],
}
