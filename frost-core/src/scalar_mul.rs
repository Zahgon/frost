
#![allow(clippy::indexing_slicing)]

use core::{
    borrow::Borrow,
    fmt::{Debug, Result},
    marker::PhantomData,
};

use alloc::vec::Vec;

use crate::{Ciphersuite, Element, Field, Group, Scalar};

pub trait NonAdjacentForm<C: Ciphersuite> {
    fn non_adjacent_form(&self, w: usize) -> Vec<i8>;
}

impl<C> NonAdjacentForm<C> for Scalar<C>
where
    C: Ciphersuite,
{
    
    fn non_adjacent_form(&self, w: usize) -> Vec<i8> { panic!("STUB: not implemented") }
}

pub trait VartimeMultiscalarMul<C: Ciphersuite>: Clone {
    
    fn optional_multiscalar_mul<I, J>(scalars: I, elements: J) -> Option<Self>
    where
        I: IntoIterator,
        I::Item: Borrow<Scalar<C>>,
        J: IntoIterator<Item = Option<Self>>;

    fn vartime_multiscalar_mul<I, J>(scalars: I, elements: J) -> Self
    where
        I: IntoIterator,
        I::Item: Borrow<Scalar<C>>,
        J: IntoIterator,
        J::Item: Borrow<Self>,
    { panic!("STUB: not implemented") }
}

impl<C> VartimeMultiscalarMul<C> for Element<C>
where
    C: Ciphersuite,
{
    #[allow(clippy::comparison_chain)]
    fn optional_multiscalar_mul<I, J>(scalars: I, elements: J) -> Option<Element<C>>
    where
        I: IntoIterator,
        I::Item: Borrow<Scalar<C>>,
        J: IntoIterator<Item = Option<Element<C>>>,
    { panic!("STUB: not implemented") }
}

#[derive(Copy, Clone)]
pub(crate) struct LookupTable5<C, T> {
    pub(crate) bytes: [T; 8],
    pub(crate) _marker: PhantomData<C>,
}

impl<C: Ciphersuite, T: Copy> LookupTable5<C, T> {
    
    pub fn select(&self, x: usize) -> T { panic!("STUB: not implemented") }
}

impl<C: Ciphersuite, T: Debug> Debug for LookupTable5<C, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> Result { panic!("STUB: not implemented") }
}

impl<'a, C> From<&'a Element<C>> for LookupTable5<C, Element<C>>
where
    C: Ciphersuite,
{
    fn from(A: &'a Element<C>) -> Self { panic!("STUB: not implemented") }
}
