#[inline]
pub(crate) fn num_octets<N>(num_bits: N) -> usize
where
    usize: From<N>,
{
    usize::from(num_bits).div_ceil(8)
}

#[cfg(test)]
mod tests {
    use super::num_octets;

    #[test]
    fn num_octets_rounds_up_to_fit_all_bits() {
        assert_eq!(num_octets(0usize), 0);
        assert_eq!(num_octets(8usize), 1);
        assert_eq!(num_octets(9usize), 2);
    }
}
