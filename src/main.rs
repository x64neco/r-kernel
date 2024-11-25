#![no_std]
#![no_main]
#![feature(panic_info_message)]
#![feature(const_trait_impl)]
#![feature(naked_functions)]
#![feature(asm_experimental_arch)]
#![feature(fn_align)]

use core::{
    arch::{asm, global_asm},
    borrow::Borrow,
    ptr,
};
mod allocator;
mod interrupt;
mod mem;
mod page;
mod print;
mod proc;
mod trap;
use alloc::{collections::VecDeque, string::ToString, vec, };
use print::Writer;
use proc::{yield_, CURRENT_PROC, IDLE_PROC};
use stvec::TrapMode;
use trap::{trap_entry, vec_trap_entry};
extern crate alloc;
use crate::{interrupt::init_timer, proc::print_process};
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

#[no_mangle]
fn main() {
    /*
    unsafe {
        IDLE_PROC = proc::Process::new(idle_task);
        CURRENT_PROC = IDLE_PROC;
    }

    //sepc::write(task_a as usize);

    unsafe {
       //asm!("unimp")
    }

    proc::Process::new(task_a);
    proc::Process::new(task_b);

    init_timer();

    unsafe {
        sie::set_stimer();
        riscv::interrupt::supervisor::enable();
    }

    yield_();
    */

    vu8();

    shutdown();
}

///割り込み前のpsに飛んでるからprintlnが起点
#[no_mangle]
#[repr(align(4))]
extern "C" fn task_a() {
    let mut i = 0;
    println!("starting process A");

    loop {
        println!("A: {}", i);
        //println!("A");
        //te();

        for _ in 0..100000000 {
            unsafe { asm!("nop") }
        }
        i += 1;
    }
    //println!("end process A");
}

#[no_mangle]
#[repr(align(4))]
extern "C" fn task_b() {
    println!("starting process B");
    let mut i = 0;
    //te();

    loop {
        println!("B: {}", i);
        //println!("B");

        //te();

        for _ in 0..100000000 {
            unsafe { asm!("nop") }
        }
        i += 1;
    }
    //println!("end process B");
}

#[panic_handler]
#[no_mangle]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    trap::print_trap();
    println!("{:?}", _info);
    //shutdown();
    loop {
        riscv::asm::wfi();
    }
}

#[no_mangle]
fn shutdown() {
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
    let vector1 = vec![1u8, 2, 3];
    let vector2 = vec![5u8, 6, 7];
    let mut result = vec![0u8, 0, 0, 0];

    let vector_length = vector1.len() as u32;

    unsafe {
        asm!(
            "vsetvli t0, {0}, e8, m1, ta, ma",
            "vle8.v v1, ({1})",
            "vle8.v v2, ({2})",
            "vadd.vv v3, v1, v2",
            "vse8.v v3, ({3})",
            in(reg) vector_length,
            in(reg) vector1.as_ptr(),
            in(reg) vector2.as_ptr(),
            in(reg) result.as_mut_ptr()
        );
    }

    println!("Result: {:?}", result);

    //let vector1:alloc::vec::Vec<u8> = (0..128).collect();


    /*  Gray Scale */
    let mut vector1 = alloc::vec::Vec::with_capacity(129);
    for i in 0..32 {
        vector1.push(i as u8);
        vector1.push(i as u8);
        vector1.push(i as u8);
    } 
    
    let w_r = 77;
    let w_g = 150;
    let w_b = 29;

    let vector_length = vector1.len();

    let mut result4 = vec![0u16;32];
    let mut result5 = vec![0u16;32];
    let mut result6 = vec![0u16;32];

    println!("Result4: {:?}", vector1);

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
    println!("Result4: {:?}", result4);

    /* Edge */
    let gap = 5;
    unsafe {
        asm!(
            "vsetvli t0, {vl}, e8, m1, ta, ma",//8bitモード切り替え
            
            
            vl = in(reg) vector_length,
        );
    }
        

}


fn rg() {

}


#[no_mangle]
#[repr(align(4))]
extern "C" fn idle_task() {
    println!("idle");
    loop {
        // 何もしない、または低優先度のタスクを実行
        //unsafe { asm!("nop") }
    }
}

