
use alloc::{string::ToString, vec::Vec};
use derive_getters::Getters;

use crate::{Ciphersuite, Element, Error, Field, Group, Scalar};

#[derive(Copy, Clone, Eq, PartialEq, Getters)]
pub struct Signature<C: Ciphersuite> {
    
    pub(crate) R: Element<C>,
    
    pub(crate) z: Scalar<C>,
}

impl<C> Signature<C>
where
    C: Ciphersuite,
    C::Group: Group,
    <C::Group as Group>::Field: Field,
{
    
    #[cfg(feature = "internals")]
    pub fn new(
        R: <C::Group as Group>::Element,
        z: <<C::Group as Group>::Field as Field>::Scalar,
    ) -> Self { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "internals", visibility::make(pub))]
    pub(crate) fn default_deserialize(bytes: &[u8]) -> Result<Self, Error<C>> { panic!("STUB: not implemented") }

    pub fn deserialize(bytes: &[u8]) -> Result<Self, Error<C>> { panic!("STUB: not implemented") }

    #[cfg_attr(feature = "internals", visibility::make(pub))]
    pub(crate) fn default_serialize(&self) -> Result<Vec<u8>, Error<C>> { panic!("STUB: not implemented") }

    pub fn serialize(&self) -> Result<Vec<u8>, Error<C>> { panic!("STUB: not implemented") }
}

#[cfg(feature = "serde")]
impl<C> serde::Serialize for Signature<C>
where
    C: Ciphersuite,
    C::Group: Group,
    <C::Group as Group>::Field: Field,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    { panic!("STUB: not implemented") }
}

#[cfg(feature = "serde")]
impl<'de, C> serde::Deserialize<'de> for Signature<C>
where
    C: Ciphersuite,
    C::Group: Group,
    <C::Group as Group>::Field: Field,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    { panic!("STUB: not implemented") }
}

impl<C: Ciphersuite> core::fmt::Debug for Signature<C> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { panic!("STUB: not implemented") }
}
