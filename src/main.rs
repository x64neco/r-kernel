#![no_std]
#![no_main]
#![feature(lang_items)]
#![feature(panic_info_message)]
#![feature(const_trait_impl)]
#![feature(naked_functions)]
#![feature(asm_experimental_arch)]
#![feature(fn_align)]

use core::{
    arch::{asm, global_asm},
    borrow::Borrow,
    ptr, result,
};
mod allocator;
mod interrupt;
mod mem;
mod page;
mod print;
mod proc;
mod trap;
use alloc::{collections::VecDeque, fmt::format, string::ToString, vec};
use print::Writer;
use proc::{yield_, CURRENT_PROC, IDLE_PROC};
use stvec::TrapMode;
use trap::{trap_entry, vec_trap_entry};
extern crate alloc;
use crate::{interrupt::init_timer, proc::print_process};
use alloc::format;
use riscv::register::*;

#[no_mangle]
static INIT_SP: [u8; 4096 * 1028] = [0; 4096 * 1028];

#[no_mangle]
static STACK_SIZE: usize = 4096 * 1028;

#[no_mangle]
pub static mut TIME: u128 = 0;

#[no_mangle]
#[link_section = ".entry"]
pub unsafe extern "C" fn _entry() {
    asm!("la sp, INIT_SP", "ld a0, STACK_SIZE", "add sp, sp, a0",);

    //trapをシステムyレジスタに登録
    let addr_trap_entry = vec_trap_entry as usize;
    stvec::write(addr_trap_entry, TrapMode::Vectored);

    main();
}

extern "C" {
    fn loop_count(limit: u64) -> u64;
}

#[no_mangle]
fn main() {
    // unsafe {
    //     IDLE_PROC = proc::Process::new(idle_task);
    //     CURRENT_PROC = IDLE_PROC;
    // }

    //sepc::write(task_a as usize);

    unsafe {
        //asm!("unimp")
    }

    //proc::Process::new(task_a);
    //proc::Process::new(task_b);

    // init_timer();

    // unsafe {
    //     sie::set_stimer();
    //     riscv::interrupt::supervisor::enable();
    // }

    //yield_();

    //vu8();

    unsafe {
        let result = loop_count(10); // limit=10
        println!("{}", result);
    }
    shutdown();
}

///割り込み前のpsに飛んでるからprintlnが起点
#[no_mangle]
extern "C" fn task_a() {
    let mut i = 0;
    println!("starting process A");

    loop {
        println!("A: {}", i);
        //println!("A");
        //te();
        yield_();

        for _ in 0..100000000 {
            unsafe { asm!("nop") }
        }
        i += 1;
    }
    //println!("end process A");
}

#[no_mangle]
extern "C" fn task_b() {
    println!("starting process B");
    let mut i = 0;
    //te();

    loop {
        println!("B: {}", i);
        //println!("B");
        yield_();

        //te();

        for _ in 0..100000000 {
            unsafe { asm!("nop") }
        }
        i += 1;
    }
    //println!("end process B");
}

#[lang = "panic_impl"]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    trap::print_trap();
    println!("{:?}", _info);
    //shutdown();
    loop {
        riscv::asm::wfi();
    }
}

#[no_mangle]
extern "C" fn shutdown() {
    unsafe {
        asm!(
            "ecall",
            in("a6") 0,
            in("a7") 8,
        );
    }
}

/*



fn task_c() {
    println!("starting process C\n");
    loop {
        println!("C");
        //yield_();

        /*
        unsafe {
            switch_context(&mut (*PROC_B).sp, &(*PROC_A).sp);
        }
        */

        for _ in 0..400000000 {
            unsafe { asm!("nop") }
        }
    }
}


fn sleep() {
    loop {
        unsafe { asm!("nop") }
    }
}

fn vi32() {
    /*
        unsafe {

        let a = [0,1,2,3,4,5];
        let b = [1,1,1,1,1,1];
        let lo : u32;
        rvv_asm::rvv_asm!(
            "vsetvl x5, s3, t6",
            "1: vle256.v v3, (a0), vm",
            "2:",
            "li {lo}, 4",
            lo = out(reg) lo,
        );
    }
    */

    let vector1 = [1, 2, 3, 4];
    let vector2 = [5, 6, 7, 8];
    let mut result = [0, 0, 0, 0];

    let vector_length = vector1.len() as u32;

    unsafe {
        asm!(
            "vsetvli t0, {0}, e32, m1, ta, ma",
            "vle32.v v1, ({1})",
            "vle32.v v2, ({2})",
            "vadd.vv v3, v1, v2",
            "vse32.v v3, ({3})",
            in(reg) vector_length,
            in(reg) &vector1 as *const i32,
            in(reg) &vector2 as *const i32,
            in(reg) &mut result as *mut i32
        );
    }

    println!("Result: {:?}", result);
}
*/

fn vu8() {
    unsafe {
        let mut r: alloc::vec::Vec<u8> = vec![0u8; 16];
        let vector1: vec::Vec<u8> = (10..16 + 10).collect();
        let vector2: vec::Vec<u8> = (5..16 + 5).collect();
        let vector_length = vector1.len();
        asm!(
            "vsetvli t0, {vl}, e8, m1, ta, ma",//8bitモード切り替え
            "vle8.v v1, ({p0})",
            "vle8.v v2, ({p1})",
            "vmsgtu.vv v0, v2, v1",
            "vmerge.vvm v30, v1, v2, v0",
            vl = in(reg) vector_length,
            p0 = in(reg) vector1.as_ptr(),
            p1 = in(reg) vector2.as_ptr(),
        );

        asm!(
            "vse8.v v30, ({r4})",
            r4 = in(reg) r.as_mut_ptr(),
        );

        println!("v22: {:?}", r);
    }

    let vector1 = vec![10u8, 2, 3];
    let vector2 = vec![5u8, 6, 7];
    let mut result = vec![0u8, 0, 0];

    let vector_length = vector1.len() as u32;
    let s = 10;
    unsafe {
        asm!(
            "vsetvli t0, {0}, e8, m1, ta, ma",
            "vle8.v v1, ({1})",
            "vle8.v v2, ({2})",
            "vadd.vv v1, v1, v2",
            "vse8.v v1, ({3})",
            in(reg) vector_length,
            in(reg) vector1.as_ptr(),
            in(reg) vector2.as_ptr(),
            in(reg) result.as_mut_ptr(),
            //in(reg) s,
        );
    }

    //println!("Result: {:?}", result);

    //let vector1:alloc::vec::Vec<u8> = (0..128).collect();

    /*  Gray Scale */
    let mut vector1 = alloc::vec::Vec::with_capacity(129);
    for i in 0..16 {
        vector1.push(i as u8);
        vector1.push(i as u8);
        vector1.push(i as u8);
    }

    let w_r = 77;
    let w_g = 150;
    let w_b = 29;

    let vector_length = vector1.len();

    let mut result4 = vec![0u16; 8];
    let mut result5 = vec![0u16; 32];
    let mut result6 = vec![0u16; 32];

    //println!("Result4: {:?}", vector1);
    //v31まで使える。

    unsafe {
        asm!(
            "vsetvli t0, {vl}, e8, m1, ta, ma",//8bitモード切り替え
            "vlseg3e8.v v8, ({v1})", //3つ飛ばしでロード v8,v9,v10

            "vwmulu.vx v2, v8, {w_r}",//v8にw_rを掛けて16bitで保存
            //vwmaccu.vx vd, rs1, vs2, ベクトル幅拡張整数乗算加算命令
            "vwmaccu.vx v2, {w_g}, v9",
            "vwmaccu.vx v2, {w_b}, v10",

            "vsetvli x0, x0, e16, m1, ta, ma", //16bitモード切り替え
            "vsrl.vi v1, v2, 8",//右シフト8bit
            "vse16.v v1, ({r4})",

            vl = in(reg) vector_length,
            v1 = in(reg) vector1.as_ptr(),

            r4 = in(reg) result4.as_mut_ptr(),

            w_r = in(reg) w_r,
            w_g = in(reg) w_g,
            w_b = in(reg) w_b,

        );
    }
    println!("");
    //println!("Result4: {:?}", result4);

    /* Edge */
    let gap = 5;

    let p0: alloc::vec::Vec<u8> = vec![0; 16];
    let p1: alloc::vec::Vec<u8> = vec![255; 16];

    let mut r: alloc::vec::Vec<u8> = vec![0u8; 16];

    let vector_length = 16;

    //load
    unsafe {
        asm!(
            "vsetvli x0, {vl}, e8, m1, ta, ma",//8bitモード切り替え

            "vle8.v v1, ({p0})",
            "vle8.v v2, ({p1})",
            "vle8.v v3, ({p0})",

            "vle8.v v4, ({p1})",
            "vle8.v v5, ({p0})",
            "vle8.v v6, ({p1})",

            "vle8.v v7, ({p0})",
            "vle8.v v8, ({p1})",
            "vle8.v v9, ({p0})",

            vl = in(reg) vector_length,
            p0 = in(reg) p0.as_ptr(),
            p1 = in(reg) p1.as_ptr(),

        );

        //v1~31レジスタをrodcell_groupがもう一回動かした時に上書きしてる(例v10は上書きされている)
        rodcell_group::<1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 31>(5);

        let mut r: alloc::vec::Vec<u8> = vec![0u8; 16];
        asm!(
            "vse8.v v31, ({r4})",
            r4 = in(reg) r.as_mut_ptr(),
        );
        println!("途中: {:?}", r);

        rodcell_group::<1, 1, 2, 3, 4, 5, 6, 7, 8, 10, 30>(5);
        rodcell_group::<8, 8, 9, 5, 6, 7, 2, 3, 4, 10, 29>(5);
        rodcell_group::<2, 2, 4, 3, 5, 7, 6, 6, 8, 10, 28>(5);

        // let mut r: alloc::vec::Vec<u8> = vec![0u8; 16];
        // asm!(
        //     "vse8.v v8, ({r4})",
        //     r4 = in(reg) r.as_mut_ptr(),
        // );
        // println!("途中: {:?}", r);

        rodcell_group_or::<31, 30, 29, 28, 31>();

        rodcell_group::<5, 5, 8, 2, 4, 7, 1, 3, 6, 10, 30>(5);
        rodcell_group::<0, 0, 3, 1, 4, 6, 2, 5, 7, 10, 29>(5);
        rodcell_group::<0, 3, 6, 1, 4, 7, 2, 5, 8, 10, 28>(5);
        rodcell_group::<3, 3, 6, 0, 4, 7, 1, 5, 8, 10, 27>(5);
        rodcell_group_or::<30, 29, 28, 27, 30>();

        rodcell_group::<2, 2, 5, 1, 4, 8, 0, 3, 7, 10, 29>(5);
        rodcell_group::<1, 1, 5, 0, 4, 8, 3, 3, 7, 10, 28>(5);
        rodcell_group::<1, 1, 2, 0, 4, 5, 3, 7, 8, 10, 27>(5);
        rodcell_group::<6, 6, 7, 3, 4, 8, 0, 1, 5, 10, 26>(5);
        rodcell_group_or::<29, 28, 27, 26, 29>();

        asm!("vor.vv v10, v31, v30", "vor.vv v10, v10, v29",);

        asm!(
            "vse8.v v10, ({r4})",
            r4 = in(reg) r.as_mut_ptr(),
        );

        println!("結果: {:?}", r);
    }

    //const_asm_test();

    //rc0(5); //v9
    //rc1(); //v10
}

///outputの値を+13しても31に超えないように
/// 実実装

unsafe fn rodcell_group<
    const arg0: u8,
    const arg1: u8,
    const arg2: u8,
    const arg3: u8,
    const arg4: u8,
    const arg5: u8,
    const arg6: u8,
    const arg7: u8,
    const arg8: u8,
    const start: u8,
    const output: u8,
>(
    gap: u8,
) {
    asm!(
     //"vsetvli t0, {1}, e8, m1, ta, ma",//8bitモード切り替え
     //min_left v9
     "vminu.vv v{min_left}, v{arg0}, v{arg1}",
     "vminu.vv v{min_left}, v{min_left}, v{arg2}", //v9に上書きは怖い

     //min_right v10
     "vminu.vv v{min_right}, v{arg6}, v{arg7}",
     "vminu.vv v{min_right}, v{min_right}, v{arg8}",

     //min_lr v11
     "vminu.vv v{min_lr}, v{min_left}, v{min_right}",

     //max_center v12
     "vmaxu.vv v{max_center}, v{arg3}, v{arg4}",
     "vmaxu.vv v{max_center}, v{max_center}, v{arg5}",

     //max_cg = max_center + gap v13
     "vsaddu.vx v{max_cg}, v{max_center}, {gap}",

     //cmp0 = cmp(min_lr, max_cg) v13
     "vmsgtu.vv v0, v{min_lr}, v{max_cg}",
     "vmerge.vvm v{cmp0}, v{max_cg}, v{min_lr}, v0",

     //max_left v14
     "vmaxu.vv v{max_left}, v{arg0}, v{arg1}",
     "vmaxu.vv v{max_left}, v{max_left}, v{arg2}", //v14に上書きは怖い

     //max_cl = max(max_center, max_left); v14
     "vmaxu.vv v{max_cl}, v{max_center}, v{max_left}", //v14に上書きは怖い

     //max_lg = max_cl + gap v14
     //符号なし整数飽和加算命令
     "vsaddu.vx v{max_lg}, v{max_cl}, {gap}",

     //cmp2 = cmp(min_right, max_lg) v14
     "vmsgt.vv v0, v{min_right}, v{max_lg}",
     "vmerge.vvm v{cmp2}, v{max_lg}, v{min_right}, v0",

     //max_xr v15
     "vmaxu.vv v{max_xr}, v{arg6}, v{arg7}",
     "vmaxu.vv v{max_xr}, v{max_xr}, v{arg8}",

     //max_cr = max(max_center, max_xr); v16
     "vmaxu.vv v{max_cr}, v{max_center}, v{max_xr}",

     //max_rg = max_cr + gap v17
     "vsaddu.vx v{max_rg}, v{max_cr}, {gap}",

     //cmp1 = cmp(min_left, max_rg);
     "vmsgt.vv v0, v{max_rg}, v{min_left}",
     "vmerge.vvm v{cmp1}, v{min_left}, v{max_rg}, v0",

     //cmp = (cmp0 | cmp1) | cmp2;
     "vor.vv v{output}, v{cmp0}, v{cmp1}",
     "vor.vv v{output}, v{output}, v{cmp2}",

     gap = in(reg) gap,
     arg0 = const arg0,
     arg1 = const arg1,
     arg2 = const arg2,
     arg3 = const arg3,
     arg4 = const arg4,
     arg5 = const arg5,
     arg6 = const arg6,
     arg7 = const arg7,
     arg8 = const arg8,
     output = const output,
     min_left = const start,
     min_right = const start + 1,
     min_lr = const start + 2,
     max_center = const start + 3,
     max_cg = const start + 4,
     cmp0  = const start + 5,
     max_left = const start + 6,
     max_cl  = const start + 7,
     max_lg = const start + 8,
     cmp2 = const start + 9,
     max_xr  = const start + 10,
     max_cr   = const start + 11,
     max_rg =  const start + 12,
     cmp1 = const start + 13,
    );

    // let mut r: alloc::vec::Vec<u8> = vec![0; 16];

    // asm!(
    //     "vse8.v v{n}, ({r4})",
    //     n = const start + 9,
    //     r4 = in(reg) r.as_mut_ptr(),
    // );

    // println!("cmp0: {:?}", r);
}
///実実装
#[inline]
unsafe fn rodcell_group_or<
    const arg0: u8,
    const arg1: u8,
    const arg2: u8,
    const arg3: u8,
    const output: u8,
>() {
    asm!(
        "vor.vv v{arg1}, v{arg0}, v{arg1}",
        "vor.vv v{arg3}, v{arg2}, v{arg3}",
        "vor.vv v{output}, v{arg1}, v{arg3}",
        arg0 = const arg0,
        arg1 = const arg1,
        arg2 = const arg2,
        arg3 = const arg3,
        output = const output,
    )
}

fn rc0(gap: u8) {
    //let mut result = vec![0u8;16];

    unsafe {
        asm!(
         //"vsetvli t0, {1}, e8, m1, ta, ma",//8bitモード切り替え
         //min_left
         "vminu.vv v9, v0, v1",
         "vminu.vv v9, v9, v2", //v9に上書きは怖い

         //min_right
         "vminu.vv v10, v6, v7",
         "vminu.vv v10, v10, v8",

         //min_lr
         "vminu.vv v11, v9, v10",

         //max_center
         "vmaxu.vv v12, v3, v4",
         "vmaxu.vv v12, v12, v5",

         //max_cg = max_center + gap
         "vadd.vx v13, v12, {gap}",

         //cmp0 = cmp(min_lr, max_cg)
         "vmsgt.vv v13, v11, v13",

         //max_left
         "vmaxu.vv v14, v0, v1",
         "vmaxu.vv v14, v14, v2", //v14に上書きは怖い

         //max_cl = max(max_center, max_left);
         "vmaxu.vv v14, v12, v14", //v14に上書きは怖い

         //max_lg = max_cl + gap
         "vadd.vx v14, v14, {gap}",

         //cmp2 = cmp(min_right, max_lg)
         "vmsgt.vv v14, v10, v14",

         //max_xr
         "vmaxu.vv v15, v6, v7",
         "vmaxu.vv v15, v15, v8",

         //max_cr = max(max_center, max_xr);
         "vmaxu.vv v16, v14, v15",

         //max_rg = max_cr + gap
         "vadd.vx v17, v16, {gap}",

         //cmp1 = cmp(min_left, max_rg);
         "vmsgt.vv v18, v9, v17",

         //cmp = (cmp0 | cmp1) | cmp2;
         "vor.vv v9, v13, v18",
         "vor.vv v9, v9, v14",

         gap = in(reg) gap,

        );
    }

    //println!("Result: {:?}", result);
}

fn const_asm_test() {
    let vector2 = vec![15u8; 16];
    let vector3 = vec![255u8; 16];
    let vector4 = vec![12u8; 16];

    let mut vector5 = vec![0u8; 16];

    let vector_length = vector2.len();

    unsafe {
        const V1: u8 = 19;

        asm!(
            "vsetvli t0, {vl}, e8, m1, ta, ma",//8bitモード切り替え
            "vle8.v v{arg0}, ({p0})",
            "vle8.v v{arg1}, ({p1})",
            "vle8.v v{arg2}, ({p2})",

            "vminu.vv v{min_left}, v{arg0}, v{arg1}",
            "vminu.vv v{min_left}, v{min_left}, v{arg2}",

            "vse8.v v{min_left}, ({r4})",

            min_left = const V1,
            arg0 = const V1 + 1,
            arg1  = const V1 + 2,
            arg2  = const V1 + 3,

            vl = in(reg) vector_length,
            p1 = in(reg) vector2.as_ptr(),
            p0 = in(reg) vector3.as_ptr(),
            p2 = in(reg) vector4.as_ptr(),

            r4 = in(reg) vector5.as_mut_ptr(),


        );

        println!("{:?}", vector5);
    }
}

#[no_mangle]
extern "C" fn idle_task() {
    println!("idle");
    loop {

        // 何もしない、または低優先度のタスクを実行
        //unsafe { asm!("nop") }
    }
}
