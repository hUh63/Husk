//! ld.so.cache 字符串表的纯逻辑：扫描与逐字节复制。
//!
//! 这些函数原本直接写在 path-shim/src/rootcache.rs 里、以裸指针操作 mmap
//! 区域，因此只能靠真机跑一遍来验证。抽出来唯一的理由是可以对畸形输入做
//! 单元测试：缓存文件是「我们没有写过的字节」，截断、错偏移、缺终止符都必须
//! 在这里被拒绝，而不是读到映射之外（审核意见 2026-12-01，P1）。
//!
//! 约束没变：no_std、逐字节、不允许降级成 memcpy/memset（调用时 GOT 还没
//! 准备好），所以调用方仍然传裸指针 + 长度，这里只做逻辑。

#![no_std]

/// 统计字符串表加前缀后要增长多少字节：每个以 `/` 开头的路径多一个 root_len。
///
/// 任何一条字符串没有 NUL 终止都返回 None：那说明文件被截断或长度字段是假
/// 的，继续按 NUL 扫描要么越界、要么把 grown 算错。
pub fn prefix_growth(strings: &[u8], root_len: usize) -> Option<usize> {
    let mut grown = 0usize;
    let mut o = 0usize;
    while o < strings.len() {
        if strings[o] == b'/' {
            grown += root_len;
        }
        while o < strings.len() && strings[o] != 0 {
            o += 1;
        }
        if o >= strings.len() {
            return None;
        }
        o += 1;
    }
    Some(grown)
}

/// 复制一条 NUL 结尾的字符串，两个游标都前进到 NUL 之后。
///
/// 源或目标任一越界都返回 false。源边界是安全关键的那一个：目标容量是我们
/// 自己算出来的，而源是一份外来文件。
pub fn copy_cstr(src: &[u8], so: &mut usize, dst: &mut [u8], doff: &mut usize) -> bool {
    loop {
        if *doff >= dst.len() {
            return false;
        }
        if *so >= src.len() {
            return false;
        }
        let c = src[*so];
        dst[*doff] = c;
        *so += 1;
        *doff += 1;
        if c == 0 {
            return true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_prefix_per_absolute_path_only() {
        let table = b"libfoo.so\0/usr/lib/libfoo.so\0/opt/x/libbar.so\0";
        assert_eq!(prefix_growth(table, 10), Some(20));
        assert_eq!(prefix_growth(table, 1), Some(2));
    }

    #[test]
    fn rejects_table_without_final_nul() {
        let table = b"libfoo.so\0/usr/lib/libfoo.so";
        assert_eq!(prefix_growth(table, 10), None);
    }

    #[test]
    fn rejects_truncated_mid_string() {
        assert_eq!(prefix_growth(b"libfoo", 10), None);
    }

    #[test]
    fn empty_table_is_zero_growth() {
        assert_eq!(prefix_growth(b"", 10), Some(0));
    }

    #[test]
    fn copies_until_nul() {
        let src = b"abc\0rest";
        let mut dst = [0u8; 8];
        let mut so = 0usize;
        let mut doff = 0usize;
        assert!(copy_cstr(src, &mut so, &mut dst, &mut doff));
        assert_eq!(so, 4);
        assert_eq!(doff, 4);
        assert_eq!(&dst[..4], b"abc\0");
    }

    #[test]
    fn refuses_source_past_end() {
        let src = b"abcdef";
        let mut dst = [0u8; 16];
        let mut so = 0usize;
        let mut doff = 0usize;
        assert!(!copy_cstr(src, &mut so, &mut dst, &mut doff));
        assert_eq!(so, src.len());
        assert!(doff <= dst.len());
    }

    #[test]
    fn refuses_destination_overflow() {
        let src = b"abcdefgh\0";
        let mut dst = [0u8; 4];
        let mut so = 0usize;
        let mut doff = 0usize;
        assert!(!copy_cstr(src, &mut so, &mut dst, &mut doff));
        assert_eq!(doff, dst.len());
    }

    #[test]
    fn refuses_bogus_offset_beyond_mapping() {
        let src = b"abc\0";
        let mut dst = [0u8; 8];
        let mut so = src.len() + 4096;
        let mut doff = 0usize;
        assert!(!copy_cstr(src, &mut so, &mut dst, &mut doff));
        assert_eq!(doff, 0);
    }
}
