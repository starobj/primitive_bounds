use std::{
    fmt::Debug,
    ops::{
        Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign
    },
};

use num_traits::{
    ConstOne,
    ConstZero,
    Float,
    FromPrimitive,
    One,
    PrimInt,
    Zero,
};

pub trait Primitive:
    'static
    + Clone
    + Copy
    + Debug
    + PartialEq
    + PartialOrd
    + Send
    + Sized
    + Sync
{}

impl Primitive for u8 {}
impl Primitive for u16 {}
impl Primitive for u32 {}
impl Primitive for u64 {}
impl Primitive for i8 {}
impl Primitive for i16 {}
impl Primitive for i32 {}
impl Primitive for i64 {}
impl Primitive for f32 {}
impl Primitive for f64 {}
impl Primitive for bool {}
impl Primitive for char {}

pub trait Number:
    // Primitive
    Primitive
    + FromPrimitive
    // Add
    + Add<Output = Self>
    + AddAssign
    // Sub
    + Sub<Output = Self>
    + SubAssign
    // Mul
    + Mul<Output = Self>
    + MulAssign
    // Div
    + Div<Output = Self>
    + DivAssign
    // Rem
    + Rem<Output = Self>
    + RemAssign
    // Constant identity
    + ConstOne
    + ConstZero
    // Identity
    + One
    + Zero
{}

impl Number for u8 {}
impl Number for u16 {}
impl Number for u32 {}
impl Number for u64 {}
impl Number for i8 {}
impl Number for i16 {}
impl Number for i32 {}
impl Number for i64 {}
impl Number for f32 {}
impl Number for f64 {}

pub trait Integer:
    Number
    + PrimInt
{}

impl Integer for u8 {}
impl Integer for u16 {}
impl Integer for u32 {}
impl Integer for u64 {}
impl Integer for i8 {}
impl Integer for i16 {}
impl Integer for i32 {}
impl Integer for i64 {}

pub trait UnsignedInteger:
    // Integer
    Integer
{}

impl UnsignedInteger for u8 {}
impl UnsignedInteger for u16 {}
impl UnsignedInteger for u32 {}
impl UnsignedInteger for u64 {}

pub trait SignedInteger:
    // Integer
    Integer
    // Signed
    + Neg<Output = Self>
{}

impl SignedInteger for i8 {}
impl SignedInteger for i16 {}
impl SignedInteger for i32 {}
impl SignedInteger for i64 {}

pub trait Decimal:
    Number
    + Float
{}

impl Decimal for f32 {}
impl Decimal for f64 {}
