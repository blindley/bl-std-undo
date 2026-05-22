use anyhow::{Result, bail};

pub fn insert_multi<T>(v: &mut Vec<T>, vi: Vec<(usize, T)>) -> Result<()> {
    if vi.len() == 0 {
        return Ok(());
    }

    for i in 0..vi.len() - 1 {
        if vi[i].0 >= vi[i + 1].0 {
            bail!("insert positions must be strictly increasing (sorted and unique)");
        }
    }

    let final_len = v.len() + vi.len();
    if vi.last().unwrap().0 >= final_len {
        bail!("insert position out of bounds, must be in range [0, v.len + vi.len)");
    }

    v.reserve(vi.len());

    let mut vii = vi.len();
    let mut ii = v.len();
    for i in (0..final_len).rev() {
        if vii > 0 && i == vi[vii - 1].0 {
            vii -= 1;
            unsafe {
                let dst = v.as_mut_ptr().add(i);
                let src = &vi[vii].1 as *const T;
                dst.write(src.read());
            }
        } else {
            assert!(ii > 0);
            ii -= 1;
            unsafe {
                let dst = v.as_mut_ptr().add(i);
                let src = v.as_ptr().add(ii);
                dst.write(src.read());
            }
        }
    }

    // deallocate vi's memory, but do not drop the Ts, as they've all been moved into v
    {
        let (ptr, length, capacity) = vi.into_raw_parts();
        let ptr = ptr as *mut (usize, std::mem::ManuallyDrop<T>);
        // Create and immediately drop the Vec
        unsafe {
            Vec::from_raw_parts(ptr, length, capacity);
        }
    }

    unsafe {
        v.set_len(final_len);
    }

    Ok(())
}

pub fn remove_multi<T>(v: &mut Vec<T>, indices: &[usize]) -> Result<Vec<T>> {
    if indices.len() == 0 {
        return Ok(vec![]);
    }

    for i in 0..indices.len() - 1 {
        if indices[i] >= indices[i + 1] {
            bail!("remove indices must be strictly increasing (sorted and unique)");
        }
    }

    if *indices.last().unwrap() >= v.len() {
        bail!("remove index out of bounds, must be in range [0, v.len)");
    }

    let mut removed = Vec::with_capacity(indices.len());
    let mut ii = 0;
    let mut dst_i = 0;
    for i in 0..v.len() {
        if ii < indices.len() && i == indices[ii] {
            unsafe {
                let src = v.as_ptr().add(i);
                removed.push(src.read());
            }
            ii += 1;
        } else {
            unsafe {
                let src = v.as_ptr().add(i);
                let dst = v.as_mut_ptr().add(dst_i);
                dst.write(src.read());
            }
            dst_i += 1;
        }
    }

    unsafe {
        v.set_len(dst_i);
    }

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_multi() {
        let mut v = vec![0, 1, 2, 3];
        insert_multi(&mut v, vec![]).unwrap();
        assert_eq!(v, vec![0, 1, 2, 3]);

        let mut v = vec![];
        insert_multi(&mut v, vec![]).unwrap();
        assert_eq!(v, vec![]);
        insert_multi(&mut v, vec![(0, 0), (1, 1), (2, 2)]).unwrap();
        assert_eq!(v, vec![0, 1, 2]);

        let mut v = vec![1, 3];
        insert_multi(&mut v, vec![(0, 0), (2, 2), (4, 4)]).unwrap();
        assert_eq!(v, vec![0, 1, 2, 3, 4]);

        let mut v = vec![0, 4];
        insert_multi(&mut v, vec![(1, 1), (2, 2), (3, 3)]).unwrap();
        assert_eq!(v, vec![0, 1, 2, 3, 4]);

        let mut v = vec![3, 4, 5];
        insert_multi(&mut v, vec![(0, 0), (1, 1), (2, 2)]).unwrap();
        assert_eq!(v, vec![0, 1, 2, 3, 4, 5]);

        let mut v = vec![0, 1, 2];
        let insertions = vec![(3, 3), (4, 4), (5, 5)];
        insert_multi(&mut v, insertions).unwrap();
        assert_eq!(v, vec![0, 1, 2, 3, 4, 5]);

        let mut v = vec![0, 1, 2];
        assert!(insert_multi(&mut v, vec![(3, 3), (2, 2)]).is_err());
        assert!(insert_multi(&mut v, vec![(2, 2), (2, 2)]).is_err());
        assert!(insert_multi(&mut v, vec![(4, 4)]).is_err());
        assert!(insert_multi(&mut v.clone(), vec![(1, 1), (4, 4)]).is_ok());
        assert!(insert_multi(&mut v, vec![(1, 1), (5, 5)]).is_err());
        assert_eq!(v, vec![0, 1, 2]);
    }

    #[test]
    fn test_remove_multi() {
        let mut v = vec![0, 1, 2];
        let removed = remove_multi(&mut v, &[]).unwrap();
        assert_eq!(v, vec![0, 1, 2]);
        assert_eq!(removed, vec![]);

        let mut v = vec![0, 1, 2];
        let removed = remove_multi(&mut v, &[0, 1, 2]).unwrap();
        assert_eq!(v, vec![]);
        assert_eq!(removed, vec![0, 1, 2]);

        let mut v = vec![0, 1, 2, 3];
        let removed = remove_multi(&mut v, &[1, 3]).unwrap();
        assert_eq!(v, vec![0, 2]);
        assert_eq!(removed, vec![1, 3]);

        let mut v = vec![0, 1, 2, 3, 4];
        let removed = remove_multi(&mut v, &[0, 2, 4]).unwrap();
        assert_eq!(v, vec![1, 3]);
        assert_eq!(removed, vec![0, 2, 4]);

        let mut v = vec![0, 1, 2, 3, 4];
        let removed = remove_multi(&mut v, &[2, 3, 4]).unwrap();
        assert_eq!(v, vec![0, 1]);
        assert_eq!(removed, vec![2, 3, 4]);

        let mut v = vec![0, 1, 2, 3, 4];
        let removed = remove_multi(&mut v, &[0, 1, 2]).unwrap();
        assert_eq!(v, vec![3, 4]);
        assert_eq!(removed, vec![0, 1, 2]);

        let mut v = vec![0, 1, 2];
        assert!(remove_multi(&mut v, &[0, 1, 2, 3]).is_err());
        assert!(remove_multi(&mut v, &[0, 1, 1]).is_err());
        assert!(remove_multi(&mut v, &[3, 2]).is_err());
        assert_eq!(v, vec![0, 1, 2]);
    }
}
