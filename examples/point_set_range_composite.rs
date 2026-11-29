// verification-helper: PROBLEM https://judge.yosupo.jp/problem/point_set_range_composite

use compete_lib::data_structure::segment_tree::SegmentTree;
use proconio::input;
const MOD: u64 = 998244353;
fn main() {
    input! {
        n:usize,
        q:usize,
        ab:[(u64,u64);n]
    }

    let mut tree = SegmentTree::from_vec(ab, (1, 0), |(a1, b1), (a2, b2)| {
        (a1 * a2 % MOD, (a2 * b1 + b2) % MOD)
    });
    for _ in 0..q {
        input! {
            t:usize
        }
        match t {
            0 => {
                input! {
                    p:usize,
                    c:u64,
                    d:u64
                }
                tree.set(p, (c, d));
            }
            1 => {
                input! {
                    l:usize,
                    r:usize,
                    x:u64
                }
                let (a, b) = tree.prod(l, r);
                println!("{}", (((a * x) % MOD) + b) % MOD)
            }
            _ => unreachable!(),
        }
    }
}
