use core::{iter::Sum, num::Wrapping};

pub trait Checksum<'a>
where
    Self: Iterator<Item = &'a u8> + Sized,
{
    fn checksum<TChecksum: From<u8>>(self) -> TChecksum
    where
        Wrapping<TChecksum>: Sum,
    {
        let res: Wrapping<TChecksum> = self.map(|&x| Wrapping(TChecksum::from(x))).sum();
        res.0
    }
}

impl<'a, T: Iterator<Item = &'a u8> + Sized> Checksum<'a> for T {}

// this cannot be a function because that would require generics in constant (sizeof-) expressions, which is
// currently very unstable
macro_rules! checksum_from_offset {
    ($t: ty, $data:expr, $offset:expr) => {{
        use zerocopy::transmute_ref;

        let buf: &[u8; core::mem::size_of::<$t>()] = transmute_ref!(&$data);
        buf[$offset..].iter().checksum()
    }};
}
