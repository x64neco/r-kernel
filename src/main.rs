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

