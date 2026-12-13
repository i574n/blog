#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
trait SpiralArray<T> { fn sa_len(&self) -> usize; fn sa_get(&self, i: usize) -> T; fn sa_set(&self, i: usize, v: T); fn sa_to_vec(&self) -> Vec<T>; fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R; fn sa_from_vec(v: Vec<T>) -> Self; }
impl<T: Clone> SpiralArray<T> for Rc<RefCell<Vec<T>>> { fn sa_len(&self) -> usize { self.borrow().len() } fn sa_get(&self, i: usize) -> T { self.borrow()[i].clone() } fn sa_set(&self, i: usize, v: T) { self.borrow_mut()[i] = v; } fn sa_to_vec(&self) -> Vec<T> { self.borrow().clone() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { f(&self.borrow()) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(RefCell::new(v)) } }
impl<T: Copy> SpiralArray<T> for Rc<Vec<std::cell::Cell<T>>> { fn sa_len(&self) -> usize { self.len() } fn sa_get(&self, i: usize) -> T { self[i].get() } fn sa_set(&self, i: usize, v: T) { self[i].set(v) } fn sa_to_vec(&self) -> Vec<T> { self.iter().map(std::cell::Cell::get).collect() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { let copy: Vec<T> = self.iter().map(std::cell::Cell::get).collect(); f(&copy) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(v.into_iter().map(std::cell::Cell::new).collect()) } }
fn string_slice(value: &str, from: i64, to: i64) -> Rc<str> {
    let bytes = value.as_bytes();
    let length = bytes.len() as i64;
    if from < 0 || from > length || to < from - 1 || to >= length { std::process::abort(); }
    if to < from { return { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) }; }
    if (bytes[from as usize] & 0xC0) == 0x80 || (to + 1 < length && (bytes[(to + 1) as usize] & 0xC0) == 0x80) { std::process::exit(3); }
    let slice = &bytes[from as usize..(to + 1) as usize];
    match std::str::from_utf8(slice) { Ok(text) => Rc::<str>::from(text), Err(error) => Rc::<str>::from(std::str::from_utf8(&slice[..error.valid_up_to()]).unwrap_or("")) }
}
fn string_concat(parts: &[&str]) -> Rc<str> {
    let mut joined = Rc::<[u8]>::new_uninit_slice(parts.iter().map(|part| part.len()).sum());
    let bytes = Rc::get_mut(&mut joined).unwrap().as_mut_ptr() as *mut u8;
    let mut at = 0;
    for part in parts {
        unsafe { std::ptr::copy_nonoverlapping(part.as_ptr(), bytes.add(at), part.len()) };
        at += part.len();
    }
    unsafe { Rc::from_raw(Rc::into_raw(joined.assume_init()) as *const str) }
}
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(Rc<str>, Rc<UH0>),
}
struct Mut0 { l0: i32, l1: Rc<UH0> }
#[derive(Clone)]
enum US0 {
    US0_Markup(Rc<str>),
}
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(Rc<UH1>, Rc<UH2>),
}
#[derive(Clone)]
enum UH1 {
    UH1_Text(Rc<str>),
    UH1_Code(Rc<str>),
    UH1_Strong(Rc<UH2>),
    UH1_Emph(Rc<UH2>),
    UH1_Link(Rc<str>, Rc<str>),
    UH1_Image(Rc<str>, Rc<str>),
    UH1_AutoLink(Rc<str>),
    UH1_LinkedImage(Rc<str>, Rc<str>, Rc<str>),
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(Rc<str>, US0, Rc<UH3>),
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(Rc<str>, Rc<str>, Rc<UH4>),
}
fn method1(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method2(mut v0: i32, mut v1: &Rc<RefCell<Mut0>>) -> bool {
    let v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn split_list_0(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<UH0> {
    let v2: i32 = (backend_v0.clone().len() as i32);
    let v3: bool = v2 == 0i32;
    if v3 {
        let v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH0::UH0_Cons(backend_v1, v4))
    } else {
        let v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v1.split(&*backend_v0).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
        let mut v7: i32 = (v6.borrow().len() as i32);
        let v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut s_v9: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32, l1: v8 }));
        while method2(v7, &s_v9) {
            let i_v11: i32 = s_v9.borrow().l0;
            let v12: Rc<UH0> = s_v9.borrow().l1.clone();
            let v13: Rc<str> = v6.borrow()[i_v11 as usize].clone();
            let v14: i32 = i_v11.wrapping_add(1i32);
            let v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v12));
            s_v9.borrow_mut().l0 = v14;
            s_v9.borrow_mut().l1 = v15;
            ()
        };
        let v16: Rc<UH0> = s_v9.borrow().l1.clone();
        let s_v17: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        method1(v16, s_v17)
    }
}
fn entity_6(mut v0: u8) -> Rc<str> {
    let v1: bool = v0 == b'&';
    if v1 {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&amp;"); } LIT.with(|lit| lit.clone()) };
        v2
    } else {
        let v3: bool = v0 == b'<';
        if v3 {
            let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&lt;"); } LIT.with(|lit| lit.clone()) };
            v4
        } else {
            let v5: bool = v0 == b'>';
            if v5 {
                let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&gt;"); } LIT.with(|lit| lit.clone()) };
                v6
            } else {
                let mut v7: bool = v0 == b'"';
                if v7 {
                    let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&quot;"); } LIT.with(|lit| lit.clone()) };
                    v8
                } else {
                    let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v9
                }
            }
        }
    }
}
fn escape_step_5(mut v0: Rc<str>, mut v1: i32, mut v2: i32, mut a_v3: Rc<str>) -> (i32, Rc<str>) {
    let mut c: u8 = v0.clone().as_bytes()[v1 as usize];
    let mut e: Rc<str> = entity_6(c);
    let v6: bool = &*e == "";
    if v6 {
        (v2, a_v3)
    } else {
        let mut v7: i32 = v1.wrapping_add(1i32);
        let v8: bool = v1 <= v2;
        let mut b: Rc<str> = if v8 {
            let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v9
        } else {
            let v10: i32 = v1.wrapping_sub(1i32);
            let v11: Rc<str> = string_slice(&v0, v2 as i64, v10 as i64);
            v11
        };
        let v14: Rc<str> = string_concat(&[&*a_v3, &*b, &*e]);
        (v7, v14)
    }
}
fn escape_from_4(mut s: Rc<str>, mut i_v1: i32, mut start_v2: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let v4: i32 = (s.clone().len() as i32);
        let v5: bool = i_v1 >= v4;
        if v5 {
            let v6: bool = i_v1 <= start_v2;
            let mut b: Rc<str> = if v6 {
                let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v7
            } else {
                let v8: i32 = i_v1.wrapping_sub(1i32);
                let v9: Rc<str> = string_slice(&s, start_v2 as i64, v8 as i64);
                v9
            };
            let v11: Rc<str> = string_concat(&[&*a, &*b]);
            return v11;
        } else {
            let (mut start_v12, mut acc): (i32, Rc<str>) = escape_step_5(s.clone(), i_v1, start_v2, a);
            let i_v14: i32 = i_v1.wrapping_add(1i32);
            (i_v1, start_v2, a) = (i_v14, start_v12, acc);
            continue;
        }
    }
}
fn escape_3(mut s: Rc<str>) -> US0 {
    let mut i: i32 = 0i32;
    let mut start: i32 = 0i32;
    let mut acc: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let v4: Rc<str> = escape_from_4(s, i, start, acc);
    US0::US0_Markup(v4)
}
fn markup_text_7(mut v0: US0) -> Rc<str> {
    match v0 {
        US0::US0_Markup(x) => {
            let mut x: Rc<str> = x;
            x
        }
    }
}
fn method9(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_8(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method9(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn joined_11(mut m_v0: US0, mut m_v1: US0) -> US0 {
    let mut a: Rc<str> = markup_text_7(m_v0);
    let mut b: Rc<str> = markup_text_7(m_v1);
    let v4: Rc<str> = string_concat(&[&*a, &*b]);
    US0::US0_Markup(v4)
}
fn trusted_12(mut v0: Rc<str>) -> US0 {
    US0::US0_Markup(v0)
}
fn closure0() -> Rc<dyn Fn(Rc<UH2>) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH2>) -> US0> = Rc::new(move |mut v0: Rc<UH2>| -> US0 {
        inlines_html_10(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn raw_attribute_19(mut m: US0, mut b_v1: Rc<str>) -> Rc<str> {
    let b_v4: Rc<str> = markup_text_7(m);
    let v6: Rc<str> = string_concat(&[" ", &*b_v1, "=\"", &*b_v4, "\""]);
    v6
}
fn raw_attributes_18(mut v0: Rc<UH3>) -> Rc<str> {
    match Rc::unwrap_or_clone(v0) {
        UH3::UH3_Cons(v1, v2, attrs) => {
            let v1: Rc<str> = v1;
            let v2: US0 = v2;
            let mut attrs: Rc<UH3> = attrs;
            let mut a: Rc<str> = raw_attribute_19(v2, v1);
            let mut b: Rc<str> = raw_attributes_18(attrs);
            let v6: Rc<str> = string_concat(&[&*a, &*b]);
            v6
        }
        UH3::UH3_Nil => {
            let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v7
        }
    }
}
fn element_with_17(mut b_v0: Rc<str>, mut attrs: Rc<UH3>, mut m: US0) -> US0 {
    let b_v4: Rc<str> = raw_attributes_18(attrs);
    let b_v7: Rc<str> = markup_text_7(m);
    let v11: Rc<str> = string_concat(&["<", &*b_v0, &*b_v4, ">", &*b_v7, "</", &*b_v0, ">"]);
    US0::US0_Markup(v11)
}
fn method20(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, v4) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<UH4> = v4;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn escaped_attribute_22(mut s: Rc<str>, mut v1: Rc<str>) -> (Rc<str>, US0) {
    let v2: US0 = escape_3(s);
    (v1, v2)
}
fn method21(mut v0: Rc<UH4>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, v4) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<UH4> = v4;
                let (mut v5, mut v6): (Rc<str>, US0) = escaped_attribute_22(v3, v2);
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v5, v6, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn element_16(mut tag: Rc<str>, mut v1: Rc<UH4>, mut body: US0) -> US0 {
    let s_v3: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    let v4: Rc<UH4> = method20(v1, s_v3);
    let s_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut attrs: Rc<UH3> = method21(v4, s_v5);
    element_with_17(tag, attrs, body)
}
fn anchor_15(mut v0: Rc<str>, mut body: US0) -> US0 {
    let mut tag: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("a"); } LIT.with(|lit| lit.clone()) };
    let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("href"); } LIT.with(|lit| lit.clone()) };
    let v4: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    let mut attrs: Rc<UH4> = Rc::new(UH4::UH4_Cons(v3, v0, v4));
    element_16(tag, attrs, body)
}
fn linked_14(mut s: Rc<str>, mut href: Rc<str>) -> US0 {
    let mut body: US0 = escape_3(s);
    anchor_15(href, body)
}
fn wrap_24(mut tag: Rc<str>, mut body: US0) -> US0 {
    let mut attrs: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    element_16(tag, attrs, body)
}
fn code_of_23(mut s: Rc<str>) -> US0 {
    let mut tag: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("code"); } LIT.with(|lit| lit.clone()) };
    let mut body: US0 = escape_3(s);
    wrap_24(tag, body)
}
fn quoted_27(mut s_v0: Rc<str>) -> US0 {
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
    let a_v2: US0 = trusted_12(s_v1.clone());
    let b_v3: US0 = escape_3(s_v0);
    let a_v4: US0 = joined_11(a_v2, b_v3);
    let b_v5: US0 = trusted_12(s_v1);
    joined_11(a_v4, b_v5)
}
fn image_26(mut value_v0: Rc<str>, mut value_v1: Rc<str>) -> US0 {
    let s_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<img src="); } LIT.with(|lit| lit.clone()) };
    let a_v3: US0 = trusted_12(s_v2);
    let b_v4: US0 = quoted_27(value_v1);
    let a_v5: US0 = joined_11(a_v3, b_v4);
    let s_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" alt="); } LIT.with(|lit| lit.clone()) };
    let b_v7: US0 = trusted_12(s_v6);
    let a_v8: US0 = joined_11(a_v5, b_v7);
    let b_v9: US0 = quoted_27(value_v0);
    let a_v10: US0 = joined_11(a_v8, b_v9);
    let s_v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(">"); } LIT.with(|lit| lit.clone()) };
    let b_v12: US0 = trusted_12(s_v11);
    joined_11(a_v10, b_v12)
}
fn pic_25(mut src: Rc<str>, mut alt: Rc<str>) -> US0 {
    image_26(alt, src)
}
fn link_html_28(mut href: Rc<str>, mut label: Rc<str>) -> US0 {
    linked_14(label, href)
}
fn badge_29(mut href: Rc<str>, mut src: Rc<str>, mut alt: Rc<str>) -> US0 {
    let mut body: US0 = image_26(alt, src);
    anchor_15(href, body)
}
fn strong_30(mut body: US0) -> US0 {
    let mut tag: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("strong"); } LIT.with(|lit| lit.clone()) };
    wrap_24(tag, body)
}
fn inline_by_13(mut v0: Rc<dyn Fn(Rc<UH2>) -> US0>, mut v1: &Rc<UH1>) -> US0 {
    match &**v1 {
        UH1::UH1_AutoLink(u) => {
            let mut u: Rc<str> = u.clone();
            linked_14(u.clone(), u.clone())
        }
        UH1::UH1_Code(s_v4) => {
            let s_v4: Rc<str> = s_v4.clone();
            code_of_23(s_v4)
        }
        UH1::UH1_Emph(y_v9) => {
            let y_v9: Rc<UH2> = y_v9.clone();
            let mut tag: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("em"); } LIT.with(|lit| lit.clone()) };
            let mut body: US0 = v0(y_v9);
            wrap_24(tag, body)
        }
        UH1::UH1_Image(i_v16, i_v17) => {
            let i_v16: Rc<str> = i_v16.clone();
            let i_v17: Rc<str> = i_v17.clone();
            pic_25(i_v17, i_v16)
        }
        UH1::UH1_Link(l_v13, l_v14) => {
            let l_v13: Rc<str> = l_v13.clone();
            let l_v14: Rc<str> = l_v14.clone();
            link_html_28(l_v14, l_v13)
        }
        UH1::UH1_LinkedImage(b_v21, b_v22, b_v23) => {
            let b_v21: Rc<str> = b_v21.clone();
            let b_v22: Rc<str> = b_v22.clone();
            let b_v23: Rc<str> = b_v23.clone();
            badge_29(b_v23, b_v22, b_v21)
        }
        UH1::UH1_Strong(y_v6) => {
            let y_v6: Rc<UH2> = y_v6.clone();
            let mut m: US0 = v0(y_v6);
            strong_30(m)
        }
        UH1::UH1_Text(s_v2) => {
            let s_v2: Rc<str> = s_v2.clone();
            escape_3(s_v2)
        }
    }
}
fn inlines_html_10(mut v0: Rc<UH2>) -> US0 {
    match Rc::unwrap_or_clone(v0) {
        UH2::UH2_Cons(x, xs) => {
            let mut x: Rc<UH1> = x;
            let mut xs: Rc<UH2> = xs;
            let mut r: Rc<dyn Fn(Rc<UH2>) -> US0> = closure0();
            let mut a: US0 = inline_by_13(r, &x);
            let mut b: US0 = inlines_html_10(xs);
            joined_11(a, b)
        }
        UH2::UH2_Nil => {
            let mut s: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            trusted_12(s)
        }
    }
}
fn method31(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH0>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH0> = v4;
                v0.borrow_mut().push(v3);
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn method33(mut v0: std::path::PathBuf) -> std::path::PathBuf {
    v0
}
fn method32(mut x_v0: Rc<str>, mut x_v1: Rc<str>) -> Rc<str> {
    let x_v3: &str = &*x_v0;
    let backend_v5: std::string::String = String::from(x_v3);
    let mut v7: std::path::PathBuf = std::path::PathBuf::from(backend_v5);
    let x_v9: &str = &*x_v1;
    let v11: std::string::String = String::from(x_v9);
    let x_v13: std::path::PathBuf = v7.join(v11);
    let mut path_buf: std::path::PathBuf = method33(x_v13);
    let x_v16: std::path::Display = path_buf.display();
    let backend_v18: std::string::String = format!("{}", x_v16);
    let v20: Rc<str> = Rc::<str>::from(String::as_str(&backend_v18));
    v20
}
fn directory_get_parent_34(mut backend_v0: Rc<str>) -> Option<Rc<str>> {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf_v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let parent_v8: Option<std::path::PathBuf> = path_buf_v6.parent().map(std::path::PathBuf::from);
    let v10: bool = true; let _optionm_map_ = parent_v8.map(|x| { //;
    let x_v12: std::path::PathBuf = x;
    let mut path_buf_v13: std::path::PathBuf = method33(x_v12.clone());
    let x_v15: std::path::Display = path_buf_v13.display();
    let backend_v17: std::string::String = format!("{}", x_v15);
    let mut result: Rc<str> = Rc::<str>::from(String::as_str(&backend_v17));
    let v21: bool = true; result });
    let v23: Option<Rc<str>> = _optionm_map_;
    v23
}
fn spiral_main() -> i32 {
    let separator_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("inl twice f x = f (f x)\ntwice ((+) 1i32) 40i32"); } LIT.with(|lit| lit.clone()) };
    let mut c: Rc<UH0> = split_list_0(separator_v0.clone(), s_v1.clone());
    let a_v3: Rc<UH0> = split_list_0(separator_v0.clone(), s_v1);
    let s_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("2026-10-18"); } LIT.with(|lit| lit.clone()) };
    let m_v5: US0 = escape_3(s_v4.clone());
    let b_v6: Rc<str> = markup_text_7(m_v5);
    let s_v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("showcase"); } LIT.with(|lit| lit.clone()) };
    let m_v15: US0 = escape_3(s_v14.clone());
    let b_v16: Rc<str> = markup_text_7(m_v15);
    let s_v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Every Block, Once"); } LIT.with(|lit| lit.clone()) };
    let m_v20: US0 = escape_3(s_v19.clone());
    let b_v21: Rc<str> = markup_text_7(m_v20);
    let s_v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("A sample post that renders every block the blog engine has."); } LIT.with(|lit| lit.clone()) };
    let m_v26: US0 = escape_3(s_v25.clone());
    let b_v27: Rc<str> = markup_text_7(m_v26);
    let m_v33: US0 = escape_3(s_v4.clone());
    let b_v34: Rc<str> = markup_text_7(m_v33);
    let m_v42: US0 = escape_3(s_v14.clone());
    let b_v43: Rc<str> = markup_text_7(m_v42);
    let m_v46: US0 = escape_3(s_v19.clone());
    let b_v47: Rc<str> = markup_text_7(m_v46);
    let m_v51: US0 = escape_3(s_v25.clone());
    let b_v52: Rc<str> = markup_text_7(m_v51);
    let m_v56: US0 = escape_3(s_v4.clone());
    let b_v57: Rc<str> = markup_text_7(m_v56);
    let s_v65: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("showcase-release"); } LIT.with(|lit| lit.clone()) };
    let m_v66: US0 = escape_3(s_v65.clone());
    let b_v67: Rc<str> = markup_text_7(m_v66);
    let s_v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Engine Release Notes"); } LIT.with(|lit| lit.clone()) };
    let m_v71: US0 = escape_3(s_v70.clone());
    let b_v72: Rc<str> = markup_text_7(m_v71);
    let s_v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("A sample release entry, so the Releases tab has content."); } LIT.with(|lit| lit.clone()) };
    let m_v77: US0 = escape_3(s_v76.clone());
    let b_v78: Rc<str> = markup_text_7(m_v77);
    let s_v84: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Spiral Blog"); } LIT.with(|lit| lit.clone()) };
    let m_v85: US0 = escape_3(s_v84.clone());
    let b_v86: Rc<str> = markup_text_7(m_v85);
    let s_v89: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("https://i574n.github.io/blog/"); } LIT.with(|lit| lit.clone()) };
    let m_v90: US0 = escape_3(s_v89);
    let canonical_v91: Rc<str> = markup_text_7(m_v90);
    let s_v92: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Articles and release notes about the Spiral language and its tools."); } LIT.with(|lit| lit.clone()) };
    let m_v93: US0 = escape_3(s_v92.clone());
    let b_v94: Rc<str> = markup_text_7(m_v93);
    let m_v103: US0 = escape_3(s_v84.clone());
    let b_v104: Rc<str> = markup_text_7(m_v103);
    let m_v108: US0 = escape_3(s_v92.clone());
    let b_v109: Rc<str> = markup_text_7(m_v108);
    let a_v112: Rc<str> = string_concat(&["<meta name=\"description\" content=\"", &*b_v94, "\"><link rel=\"canonical\" href=\"", &*canonical_v91, "\"><link rel=\"alternate\" type=\"application/rss+xml\" title=\"Spiral Blog\" href=\"/blog/rss.xml\"><meta property=\"og:title\" content=\"", &*b_v104, "\"><meta property=\"og:description\" content=\"", &*b_v109, "\">"]);
    let m_v113: US0 = escape_3(canonical_v91);
    let b_v114: Rc<str> = markup_text_7(m_v113);
    let s_v118: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("website"); } LIT.with(|lit| lit.clone()) };
    let m_v119: US0 = escape_3(s_v118.clone());
    let b_v120: Rc<str> = markup_text_7(m_v119);
    let mut index_page: Rc<str> = string_concat(&["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>", &*b_v86, "</title>", &*a_v112, "<meta property=\"og:url\" content=\"", &*b_v114, "\"><meta property=\"og:type\" content=\"", &*b_v120, "\"><link rel=\"stylesheet\" href=\"/blog/style.css\"></head><body><header><a class=\"home\" href=\"/blog/\">Spiral Blog</a></header><main><nav class=\"tabs\"><a href=\"/blog/\">Everything</a><a href=\"/blog/articles/\">Articles</a><a href=\"/blog/releases/\">Releases</a></nav><section class=\"featured\"><span class=\"badge\">Latest</span><li class=\"post\"><time>", &*b_v6, "</time><span class=\"kind\"></span><a href=\"/blog/", &*b_v16, "/\">", &*b_v21, "</a><p>", &*b_v27, "</p></li></section><h2 class=\"year\">2026</h2><ul><li class=\"post\"><time>", &*b_v34, "</time><span class=\"kind\"></span><a href=\"/blog/", &*b_v43, "/\">", &*b_v47, "</a><p>", &*b_v52, "</p></li><li class=\"post\"><time>", &*b_v57, "</time><span class=\"kind\">Release</span><a href=\"/blog/", &*b_v67, "/\">", &*b_v72, "</a><p>", &*b_v78, "</p></li></ul></main></body></html>"]);
    let mut acc_v133: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v134: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--ink: #1d1b2e;"); } LIT.with(|lit| lit.clone()) };
    acc_v133.borrow_mut().push(v134);
    let v135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--paper: #faf8f2;"); } LIT.with(|lit| lit.clone()) };
    acc_v133.borrow_mut().push(v135);
    let v136: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--accent: #6b4fd8;"); } LIT.with(|lit| lit.clone()) };
    acc_v133.borrow_mut().push(v136);
    let v137: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--muted: #6f6a80;"); } LIT.with(|lit| lit.clone()) };
    acc_v133.borrow_mut().push(v137);
    let v138: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--rule: #e4dfd2;"); } LIT.with(|lit| lit.clone()) };
    acc_v133.borrow_mut().push(v138);
    let backend_v139: Rc<Vec<Rc<str>>> = Rc::new(acc_v133.borrow().clone());
    let items_v140: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v139).as_ref().clone());
    let separator_v141: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
    let b_v142: Rc<str> = Rc::<str>::from((*items_v140.borrow()).join(&*separator_v141));
    let backend_v144: Rc<str> = string_concat(&[":root { ", &*b_v142, " }"]);
    let mut acc_v145: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v146: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("box-sizing: border-box;"); } LIT.with(|lit| lit.clone()) };
    acc_v145.borrow_mut().push(v146);
    let backend_v147: Rc<Vec<Rc<str>>> = Rc::new(acc_v145.borrow().clone());
    let items_v148: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v147).as_ref().clone());
    let b_v149: Rc<str> = Rc::<str>::from((*items_v148.borrow()).join(&*separator_v141));
    let backend_v151: Rc<str> = string_concat(&["* { ", &*b_v149, " }"]);
    let mut acc_v152: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v153: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v152.borrow_mut().push(v153);
    let v154: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("background: var(--paper);"); } LIT.with(|lit| lit.clone()) };
    acc_v152.borrow_mut().push(v154);
    let v155: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("color: var(--ink);"); } LIT.with(|lit| lit.clone()) };
    acc_v152.borrow_mut().push(v155.clone());
    let v156: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font: 17px/1.65 system-ui, sans-serif;"); } LIT.with(|lit| lit.clone()) };
    acc_v152.borrow_mut().push(v156);
    let backend_v157: Rc<Vec<Rc<str>>> = Rc::new(acc_v152.borrow().clone());
    let items_v158: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v157).as_ref().clone());
    let b_v159: Rc<str> = Rc::<str>::from((*items_v158.borrow()).join(&*separator_v141));
    let backend_v161: Rc<str> = string_concat(&["body { ", &*b_v159, " }"]);
    let mut acc_v162: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v163: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 18px 24px;"); } LIT.with(|lit| lit.clone()) };
    acc_v162.borrow_mut().push(v163);
    let v164: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-bottom: 1px solid var(--rule);"); } LIT.with(|lit| lit.clone()) };
    acc_v162.borrow_mut().push(v164.clone());
    let backend_v165: Rc<Vec<Rc<str>>> = Rc::new(acc_v162.borrow().clone());
    let items_v166: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v165).as_ref().clone());
    let b_v167: Rc<str> = Rc::<str>::from((*items_v166.borrow()).join(&*separator_v141));
    let backend_v169: Rc<str> = string_concat(&["header { ", &*b_v167, " }"]);
    let mut acc_v170: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v170.borrow_mut().push(v155.clone());
    let v171: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-weight: 700;"); } LIT.with(|lit| lit.clone()) };
    acc_v170.borrow_mut().push(v171.clone());
    let v172: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("text-decoration: none;"); } LIT.with(|lit| lit.clone()) };
    acc_v170.borrow_mut().push(v172.clone());
    let backend_v173: Rc<Vec<Rc<str>>> = Rc::new(acc_v170.borrow().clone());
    let items_v174: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v173).as_ref().clone());
    let b_v175: Rc<str> = Rc::<str>::from((*items_v174.borrow()).join(&*separator_v141));
    let backend_v177: Rc<str> = string_concat(&["header .home { ", &*b_v175, " }"]);
    let mut acc_v178: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v179: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("max-width: 760px;"); } LIT.with(|lit| lit.clone()) };
    acc_v178.borrow_mut().push(v179);
    let v180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 0 auto;"); } LIT.with(|lit| lit.clone()) };
    acc_v178.borrow_mut().push(v180);
    let v181: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 32px 24px 80px;"); } LIT.with(|lit| lit.clone()) };
    acc_v178.borrow_mut().push(v181);
    let backend_v182: Rc<Vec<Rc<str>>> = Rc::new(acc_v178.borrow().clone());
    let items_v183: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v182).as_ref().clone());
    let b_v184: Rc<str> = Rc::<str>::from((*items_v183.borrow()).join(&*separator_v141));
    let backend_v186: Rc<str> = string_concat(&["main { ", &*b_v184, " }"]);
    let mut acc_v187: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v187.borrow_mut().push(backend_v144);
    acc_v187.borrow_mut().push(backend_v151);
    acc_v187.borrow_mut().push(backend_v161);
    acc_v187.borrow_mut().push(backend_v169);
    acc_v187.borrow_mut().push(backend_v177);
    acc_v187.borrow_mut().push(backend_v186);
    let backend_v188: Rc<Vec<Rc<str>>> = Rc::new(acc_v187.borrow().clone());
    let items_v189: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v188).as_ref().clone());
    let backend_v190: Rc<str> = Rc::<str>::from((*items_v189.borrow()).join(&*separator_v0));
    let mut acc_v191: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v192: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("display: flex;"); } LIT.with(|lit| lit.clone()) };
    acc_v191.borrow_mut().push(v192);
    let v193: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("gap: 20px;"); } LIT.with(|lit| lit.clone()) };
    acc_v191.borrow_mut().push(v193);
    let v194: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin-bottom: 28px;"); } LIT.with(|lit| lit.clone()) };
    acc_v191.borrow_mut().push(v194);
    let backend_v195: Rc<Vec<Rc<str>>> = Rc::new(acc_v191.borrow().clone());
    let items_v196: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v195).as_ref().clone());
    let b_v197: Rc<str> = Rc::<str>::from((*items_v196.borrow()).join(&*separator_v141));
    let backend_v199: Rc<str> = string_concat(&[".tabs { ", &*b_v197, " }"]);
    let mut acc_v200: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v201: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("color: var(--muted);"); } LIT.with(|lit| lit.clone()) };
    acc_v200.borrow_mut().push(v201.clone());
    acc_v200.borrow_mut().push(v172);
    let backend_v202: Rc<Vec<Rc<str>>> = Rc::new(acc_v200.borrow().clone());
    let items_v203: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v202).as_ref().clone());
    let b_v204: Rc<str> = Rc::<str>::from((*items_v203.borrow()).join(&*separator_v141));
    let backend_v206: Rc<str> = string_concat(&[".tabs a { ", &*b_v204, " }"]);
    let mut acc_v207: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v208: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border: 1px solid var(--rule);"); } LIT.with(|lit| lit.clone()) };
    acc_v207.borrow_mut().push(v208);
    let v209: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-radius: 12px;"); } LIT.with(|lit| lit.clone()) };
    acc_v207.borrow_mut().push(v209);
    let v210: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 20px;"); } LIT.with(|lit| lit.clone()) };
    acc_v207.borrow_mut().push(v210);
    let v211: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin-bottom: 36px;"); } LIT.with(|lit| lit.clone()) };
    acc_v207.borrow_mut().push(v211);
    let backend_v212: Rc<Vec<Rc<str>>> = Rc::new(acc_v207.borrow().clone());
    let items_v213: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v212).as_ref().clone());
    let b_v214: Rc<str> = Rc::<str>::from((*items_v213.borrow()).join(&*separator_v141));
    let backend_v216: Rc<str> = string_concat(&[".featured { ", &*b_v214, " }"]);
    let mut acc_v217: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v218: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("color: var(--accent);"); } LIT.with(|lit| lit.clone()) };
    acc_v217.borrow_mut().push(v218.clone());
    let v219: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-size: 13px;"); } LIT.with(|lit| lit.clone()) };
    acc_v217.borrow_mut().push(v219);
    acc_v217.borrow_mut().push(v171);
    let v220: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("text-transform: uppercase;"); } LIT.with(|lit| lit.clone()) };
    acc_v217.borrow_mut().push(v220);
    let backend_v221: Rc<Vec<Rc<str>>> = Rc::new(acc_v217.borrow().clone());
    let items_v222: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v221).as_ref().clone());
    let b_v223: Rc<str> = Rc::<str>::from((*items_v222.borrow()).join(&*separator_v141));
    let backend_v225: Rc<str> = string_concat(&[".badge { ", &*b_v223, " }"]);
    let mut acc_v226: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v227: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-size: 15px;"); } LIT.with(|lit| lit.clone()) };
    acc_v226.borrow_mut().push(v227.clone());
    acc_v226.borrow_mut().push(v201.clone());
    acc_v226.borrow_mut().push(v164.clone());
    let v228: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding-bottom: 6px;"); } LIT.with(|lit| lit.clone()) };
    acc_v226.borrow_mut().push(v228);
    let backend_v229: Rc<Vec<Rc<str>>> = Rc::new(acc_v226.borrow().clone());
    let items_v230: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v229).as_ref().clone());
    let b_v231: Rc<str> = Rc::<str>::from((*items_v230.borrow()).join(&*separator_v141));
    let backend_v233: Rc<str> = string_concat(&[".year { ", &*b_v231, " }"]);
    let mut acc_v234: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v235: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("list-style: none;"); } LIT.with(|lit| lit.clone()) };
    acc_v234.borrow_mut().push(v235);
    let v236: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v234.borrow_mut().push(v236);
    let backend_v237: Rc<Vec<Rc<str>>> = Rc::new(acc_v234.borrow().clone());
    let items_v238: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v237).as_ref().clone());
    let b_v239: Rc<str> = Rc::<str>::from((*items_v238.borrow()).join(&*separator_v141));
    let backend_v241: Rc<str> = string_concat(&["ul { ", &*b_v239, " }"]);
    let mut acc_v242: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v242.borrow_mut().push(v201.clone());
    let v243: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-size: 14px;"); } LIT.with(|lit| lit.clone()) };
    acc_v242.borrow_mut().push(v243.clone());
    let v244: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin-right: 12px;"); } LIT.with(|lit| lit.clone()) };
    acc_v242.borrow_mut().push(v244);
    let backend_v245: Rc<Vec<Rc<str>>> = Rc::new(acc_v242.borrow().clone());
    let items_v246: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v245).as_ref().clone());
    let b_v247: Rc<str> = Rc::<str>::from((*items_v246.borrow()).join(&*separator_v141));
    let backend_v249: Rc<str> = string_concat(&[".post time, .kind { ", &*b_v247, " }"]);
    let mut acc_v250: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v250.borrow_mut().push(v155);
    let v251: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-weight: 600;"); } LIT.with(|lit| lit.clone()) };
    acc_v250.borrow_mut().push(v251);
    let backend_v252: Rc<Vec<Rc<str>>> = Rc::new(acc_v250.borrow().clone());
    let items_v253: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v252).as_ref().clone());
    let b_v254: Rc<str> = Rc::<str>::from((*items_v253.borrow()).join(&*separator_v141));
    let backend_v256: Rc<str> = string_concat(&[".post a { ", &*b_v254, " }"]);
    let mut acc_v257: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v257.borrow_mut().push(backend_v199);
    acc_v257.borrow_mut().push(backend_v206);
    acc_v257.borrow_mut().push(backend_v216);
    acc_v257.borrow_mut().push(backend_v225);
    acc_v257.borrow_mut().push(backend_v233);
    acc_v257.borrow_mut().push(backend_v241);
    acc_v257.borrow_mut().push(backend_v249);
    acc_v257.borrow_mut().push(backend_v256);
    let backend_v258: Rc<Vec<Rc<str>>> = Rc::new(acc_v257.borrow().clone());
    let items_v259: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v258).as_ref().clone());
    let backend_v260: Rc<str> = Rc::<str>::from((*items_v259.borrow()).join(&*separator_v0));
    let mut acc_v261: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v262: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("font-size: 42px;"); } LIT.with(|lit| lit.clone()) };
    acc_v261.borrow_mut().push(v262);
    let v263: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("line-height: 1.15;"); } LIT.with(|lit| lit.clone()) };
    acc_v261.borrow_mut().push(v263);
    let v264: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 0 0 12px;"); } LIT.with(|lit| lit.clone()) };
    acc_v261.borrow_mut().push(v264);
    let v265: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding-bottom: 14px;"); } LIT.with(|lit| lit.clone()) };
    acc_v261.borrow_mut().push(v265);
    let v266: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-bottom: 4px solid var(--accent);"); } LIT.with(|lit| lit.clone()) };
    acc_v261.borrow_mut().push(v266);
    let backend_v267: Rc<Vec<Rc<str>>> = Rc::new(acc_v261.borrow().clone());
    let items_v268: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v267).as_ref().clone());
    let b_v269: Rc<str> = Rc::<str>::from((*items_v268.borrow()).join(&*separator_v141));
    let backend_v271: Rc<str> = string_concat(&[".post-title { ", &*b_v269, " }"]);
    let mut acc_v272: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v272.borrow_mut().push(v201.clone());
    let backend_v273: Rc<Vec<Rc<str>>> = Rc::new(acc_v272.borrow().clone());
    let items_v274: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v273).as_ref().clone());
    let b_v275: Rc<str> = Rc::<str>::from((*items_v274.borrow()).join(&*separator_v141));
    let backend_v277: Rc<str> = string_concat(&[".byline { ", &*b_v275, " }"]);
    let mut acc_v278: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v279: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-left: 3px solid var(--rule);"); } LIT.with(|lit| lit.clone()) };
    acc_v278.borrow_mut().push(v279);
    let v280: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding-left: 16px;"); } LIT.with(|lit| lit.clone()) };
    acc_v278.borrow_mut().push(v280);
    let v281: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 28px 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v278.borrow_mut().push(v281);
    acc_v278.borrow_mut().push(v227);
    let backend_v282: Rc<Vec<Rc<str>>> = Rc::new(acc_v278.borrow().clone());
    let items_v283: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v282).as_ref().clone());
    let b_v284: Rc<str> = Rc::<str>::from((*items_v283.borrow()).join(&*separator_v141));
    let backend_v286: Rc<str> = string_concat(&[".toc { ", &*b_v284, " }"]);
    let mut acc_v287: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v288: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border: 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v287.borrow_mut().push(v288);
    let v289: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("text-align: center;"); } LIT.with(|lit| lit.clone()) };
    acc_v287.borrow_mut().push(v289);
    let v290: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 40px 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v287.borrow_mut().push(v290);
    let backend_v291: Rc<Vec<Rc<str>>> = Rc::new(acc_v287.borrow().clone());
    let items_v292: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v291).as_ref().clone());
    let b_v293: Rc<str> = Rc::<str>::from((*items_v292.borrow()).join(&*separator_v141));
    let backend_v295: Rc<str> = string_concat(&[".section-rule { ", &*b_v293, " }"]);
    let mut acc_v296: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v297: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("content: \"* * *\";"); } LIT.with(|lit| lit.clone()) };
    acc_v296.borrow_mut().push(v297);
    acc_v296.borrow_mut().push(v201);
    let v298: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("letter-spacing: 8px;"); } LIT.with(|lit| lit.clone()) };
    acc_v296.borrow_mut().push(v298);
    let backend_v299: Rc<Vec<Rc<str>>> = Rc::new(acc_v296.borrow().clone());
    let items_v300: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v299).as_ref().clone());
    let b_v301: Rc<str> = Rc::<str>::from((*items_v300.borrow()).join(&*separator_v141));
    let backend_v303: Rc<str> = string_concat(&[".section-rule::before { ", &*b_v301, " }"]);
    let mut acc_v304: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v305: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("background: #16141f;"); } LIT.with(|lit| lit.clone()) };
    acc_v304.borrow_mut().push(v305);
    let v306: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("color: #ece8f8;"); } LIT.with(|lit| lit.clone()) };
    acc_v304.borrow_mut().push(v306);
    let v307: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 16px;"); } LIT.with(|lit| lit.clone()) };
    acc_v304.borrow_mut().push(v307);
    let v308: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-radius: 8px;"); } LIT.with(|lit| lit.clone()) };
    acc_v304.borrow_mut().push(v308);
    let v309: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("overflow-x: auto;"); } LIT.with(|lit| lit.clone()) };
    acc_v304.borrow_mut().push(v309);
    acc_v304.borrow_mut().push(v243);
    let backend_v310: Rc<Vec<Rc<str>>> = Rc::new(acc_v304.borrow().clone());
    let items_v311: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v310).as_ref().clone());
    let b_v312: Rc<str> = Rc::<str>::from((*items_v311.borrow()).join(&*separator_v141));
    let backend_v314: Rc<str> = string_concat(&["pre { ", &*b_v312, " }"]);
    let mut acc_v315: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v315.borrow_mut().push(v218);
    let backend_v316: Rc<Vec<Rc<str>>> = Rc::new(acc_v315.borrow().clone());
    let items_v317: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v316).as_ref().clone());
    let b_v318: Rc<str> = Rc::<str>::from((*items_v317.borrow()).join(&*separator_v141));
    let backend_v320: Rc<str> = string_concat(&[".terminal .prompt { ", &*b_v318, " }"]);
    let mut acc_v321: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v322: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-collapse: collapse;"); } LIT.with(|lit| lit.clone()) };
    acc_v321.borrow_mut().push(v322);
    let v323: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("width: 100%;"); } LIT.with(|lit| lit.clone()) };
    acc_v321.borrow_mut().push(v323);
    let v324: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("margin: 20px 0;"); } LIT.with(|lit| lit.clone()) };
    acc_v321.borrow_mut().push(v324);
    let backend_v325: Rc<Vec<Rc<str>>> = Rc::new(acc_v321.borrow().clone());
    let items_v326: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v325).as_ref().clone());
    let b_v327: Rc<str> = Rc::<str>::from((*items_v326.borrow()).join(&*separator_v141));
    let backend_v329: Rc<str> = string_concat(&["table { ", &*b_v327, " }"]);
    let mut acc_v330: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v330.borrow_mut().push(v164);
    let v331: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 8px 10px;"); } LIT.with(|lit| lit.clone()) };
    acc_v330.borrow_mut().push(v331);
    let v332: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("text-align: left;"); } LIT.with(|lit| lit.clone()) };
    acc_v330.borrow_mut().push(v332);
    let backend_v333: Rc<Vec<Rc<str>>> = Rc::new(acc_v330.borrow().clone());
    let items_v334: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v333).as_ref().clone());
    let b_v335: Rc<str> = Rc::<str>::from((*items_v334.borrow()).join(&*separator_v141));
    let backend_v337: Rc<str> = string_concat(&["th, td { ", &*b_v335, " }"]);
    let mut acc_v338: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v339: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-left: 4px solid #d8a14f;"); } LIT.with(|lit| lit.clone()) };
    acc_v338.borrow_mut().push(v339);
    let v340: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("background: #fbf1df;"); } LIT.with(|lit| lit.clone()) };
    acc_v338.borrow_mut().push(v340);
    let v341: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("padding: 12px 16px;"); } LIT.with(|lit| lit.clone()) };
    acc_v338.borrow_mut().push(v341);
    let v342: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("border-radius: 4px;"); } LIT.with(|lit| lit.clone()) };
    acc_v338.borrow_mut().push(v342);
    let backend_v343: Rc<Vec<Rc<str>>> = Rc::new(acc_v338.borrow().clone());
    let items_v344: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v343).as_ref().clone());
    let b_v345: Rc<str> = Rc::<str>::from((*items_v344.borrow()).join(&*separator_v141));
    let backend_v347: Rc<str> = string_concat(&[".note { ", &*b_v345, " }"]);
    let mut acc_v348: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v348.borrow_mut().push(backend_v271);
    acc_v348.borrow_mut().push(backend_v277);
    acc_v348.borrow_mut().push(backend_v286);
    acc_v348.borrow_mut().push(backend_v295);
    acc_v348.borrow_mut().push(backend_v303);
    acc_v348.borrow_mut().push(backend_v314);
    acc_v348.borrow_mut().push(backend_v320);
    acc_v348.borrow_mut().push(backend_v329);
    acc_v348.borrow_mut().push(backend_v337);
    acc_v348.borrow_mut().push(backend_v347);
    let backend_v349: Rc<Vec<Rc<str>>> = Rc::new(acc_v348.borrow().clone());
    let items_v350: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v349).as_ref().clone());
    let backend_v351: Rc<str> = Rc::<str>::from((*items_v350.borrow()).join(&*separator_v0));
    let mut acc_v352: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    acc_v352.borrow_mut().push(backend_v190);
    acc_v352.borrow_mut().push(backend_v260);
    acc_v352.borrow_mut().push(backend_v351);
    let backend_v353: Rc<Vec<Rc<str>>> = Rc::new(acc_v352.borrow().clone());
    let items_v354: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v353).as_ref().clone());
    let mut stylesheet: Rc<str> = Rc::<str>::from((*items_v354.borrow()).join(&*separator_v0));
    let m_v356: US0 = escape_3(s_v84.clone());
    let b_v357: Rc<str> = markup_text_7(m_v356);
    let m_v362: US0 = escape_3(s_v84);
    let b_v363: Rc<str> = markup_text_7(m_v362);
    let m_v366: US0 = escape_3(s_v14.clone());
    let b_v367: Rc<str> = markup_text_7(m_v366);
    let link_v369: Rc<str> = string_concat(&["https://i574n.github.io/blog/", &*b_v367, "/"]);
    let m_v370: US0 = escape_3(s_v19.clone());
    let b_v371: Rc<str> = markup_text_7(m_v370);
    let m_v379: US0 = escape_3(s_v4.clone());
    let b_v380: Rc<str> = markup_text_7(m_v379);
    let m_v383: US0 = escape_3(s_v25.clone());
    let b_v384: Rc<str> = markup_text_7(m_v383);
    let m_v387: US0 = escape_3(s_v65.clone());
    let b_v388: Rc<str> = markup_text_7(m_v387);
    let link_v390: Rc<str> = string_concat(&["https://i574n.github.io/blog/", &*b_v388, "/"]);
    let m_v391: US0 = escape_3(s_v70.clone());
    let b_v392: Rc<str> = markup_text_7(m_v391);
    let m_v400: US0 = escape_3(s_v4.clone());
    let b_v401: Rc<str> = markup_text_7(m_v400);
    let m_v404: US0 = escape_3(s_v76.clone());
    let b_v405: Rc<str> = markup_text_7(m_v404);
    let mut feed: Rc<str> = string_concat(&["<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><channel><title>", &*b_v357, "</title><link>https://i574n.github.io/blog/</link><description>", &*b_v363, "</description><item><title>", &*b_v371, "</title><link>", &*link_v369, "</link><guid>", &*link_v369, "</guid><dc:date>", &*b_v380, "</dc:date><description>", &*b_v384, "</description></item><item><title>", &*b_v392, "</title><link>", &*link_v390, "</link><guid>", &*link_v390, "</guid><dc:date>", &*b_v401, "</dc:date><description>", &*b_v405, "</description></item></channel></rss>"]);
    let m_v412: US0 = escape_3(s_v4.clone());
    let b_v413: Rc<str> = markup_text_7(m_v412);
    let m_v421: US0 = escape_3(s_v14.clone());
    let b_v422: Rc<str> = markup_text_7(m_v421);
    let m_v425: US0 = escape_3(s_v19.clone());
    let b_v426: Rc<str> = markup_text_7(m_v425);
    let m_v430: US0 = escape_3(s_v25.clone());
    let b_v431: Rc<str> = markup_text_7(m_v430);
    let m_v437: US0 = escape_3(s_v4.clone());
    let b_v438: Rc<str> = markup_text_7(m_v437);
    let m_v446: US0 = escape_3(s_v14);
    let b_v447: Rc<str> = markup_text_7(m_v446);
    let m_v450: US0 = escape_3(s_v19.clone());
    let b_v451: Rc<str> = markup_text_7(m_v450);
    let m_v455: US0 = escape_3(s_v25.clone());
    let b_v456: Rc<str> = markup_text_7(m_v455);
    let s_v462: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Articles - Spiral Blog"); } LIT.with(|lit| lit.clone()) };
    let m_v463: US0 = escape_3(s_v462.clone());
    let b_v464: Rc<str> = markup_text_7(m_v463);
    let s_v467: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("https://i574n.github.io/blog/articles/"); } LIT.with(|lit| lit.clone()) };
    let m_v468: US0 = escape_3(s_v467);
    let canonical_v469: Rc<str> = markup_text_7(m_v468);
    let m_v470: US0 = escape_3(s_v92.clone());
    let b_v471: Rc<str> = markup_text_7(m_v470);
    let m_v480: US0 = escape_3(s_v462);
    let b_v481: Rc<str> = markup_text_7(m_v480);
    let m_v485: US0 = escape_3(s_v92.clone());
    let b_v486: Rc<str> = markup_text_7(m_v485);
    let a_v489: Rc<str> = string_concat(&["<meta name=\"description\" content=\"", &*b_v471, "\"><link rel=\"canonical\" href=\"", &*canonical_v469, "\"><link rel=\"alternate\" type=\"application/rss+xml\" title=\"Spiral Blog\" href=\"/blog/rss.xml\"><meta property=\"og:title\" content=\"", &*b_v481, "\"><meta property=\"og:description\" content=\"", &*b_v486, "\">"]);
    let m_v490: US0 = escape_3(canonical_v469);
    let b_v491: Rc<str> = markup_text_7(m_v490);
    let m_v495: US0 = escape_3(s_v118.clone());
    let b_v496: Rc<str> = markup_text_7(m_v495);
    let mut articles_page: Rc<str> = string_concat(&["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>", &*b_v464, "</title>", &*a_v489, "<meta property=\"og:url\" content=\"", &*b_v491, "\"><meta property=\"og:type\" content=\"", &*b_v496, "\"><link rel=\"stylesheet\" href=\"/blog/style.css\"></head><body><header><a class=\"home\" href=\"/blog/\">Spiral Blog</a></header><main><nav class=\"tabs\"><a href=\"/blog/\">Everything</a><a href=\"/blog/articles/\">Articles</a><a href=\"/blog/releases/\">Releases</a></nav><section class=\"featured\"><span class=\"badge\">Latest</span><li class=\"post\"><time>", &*b_v413, "</time><span class=\"kind\"></span><a href=\"/blog/", &*b_v422, "/\">", &*b_v426, "</a><p>", &*b_v431, "</p></li></section><h2 class=\"year\">2026</h2><ul><li class=\"post\"><time>", &*b_v438, "</time><span class=\"kind\"></span><a href=\"/blog/", &*b_v447, "/\">", &*b_v451, "</a><p>", &*b_v456, "</p></li></ul></main></body></html>"]);
    let m_v509: US0 = escape_3(s_v4.clone());
    let b_v510: Rc<str> = markup_text_7(m_v509);
    let m_v518: US0 = escape_3(s_v65.clone());
    let b_v519: Rc<str> = markup_text_7(m_v518);
    let m_v522: US0 = escape_3(s_v70.clone());
    let b_v523: Rc<str> = markup_text_7(m_v522);
    let m_v527: US0 = escape_3(s_v76.clone());
    let b_v528: Rc<str> = markup_text_7(m_v527);
    let m_v534: US0 = escape_3(s_v4.clone());
    let b_v535: Rc<str> = markup_text_7(m_v534);
    let m_v543: US0 = escape_3(s_v65);
    let b_v544: Rc<str> = markup_text_7(m_v543);
    let m_v547: US0 = escape_3(s_v70.clone());
    let b_v548: Rc<str> = markup_text_7(m_v547);
    let m_v552: US0 = escape_3(s_v76.clone());
    let b_v553: Rc<str> = markup_text_7(m_v552);
    let s_v559: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Releases - Spiral Blog"); } LIT.with(|lit| lit.clone()) };
    let m_v560: US0 = escape_3(s_v559.clone());
    let b_v561: Rc<str> = markup_text_7(m_v560);
    let s_v564: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("https://i574n.github.io/blog/releases/"); } LIT.with(|lit| lit.clone()) };
    let m_v565: US0 = escape_3(s_v564);
    let canonical_v566: Rc<str> = markup_text_7(m_v565);
    let m_v567: US0 = escape_3(s_v92.clone());
    let b_v568: Rc<str> = markup_text_7(m_v567);
    let m_v577: US0 = escape_3(s_v559);
    let b_v578: Rc<str> = markup_text_7(m_v577);
    let m_v582: US0 = escape_3(s_v92);
    let b_v583: Rc<str> = markup_text_7(m_v582);
    let a_v586: Rc<str> = string_concat(&["<meta name=\"description\" content=\"", &*b_v568, "\"><link rel=\"canonical\" href=\"", &*canonical_v566, "\"><link rel=\"alternate\" type=\"application/rss+xml\" title=\"Spiral Blog\" href=\"/blog/rss.xml\"><meta property=\"og:title\" content=\"", &*b_v578, "\"><meta property=\"og:description\" content=\"", &*b_v583, "\">"]);
    let m_v587: US0 = escape_3(canonical_v566);
    let b_v588: Rc<str> = markup_text_7(m_v587);
    let m_v592: US0 = escape_3(s_v118);
    let b_v593: Rc<str> = markup_text_7(m_v592);
    let mut releases_page: Rc<str> = string_concat(&["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>", &*b_v561, "</title>", &*a_v586, "<meta property=\"og:url\" content=\"", &*b_v588, "\"><meta property=\"og:type\" content=\"", &*b_v593, "\"><link rel=\"stylesheet\" href=\"/blog/style.css\"></head><body><header><a class=\"home\" href=\"/blog/\">Spiral Blog</a></header><main><nav class=\"tabs\"><a href=\"/blog/\">Everything</a><a href=\"/blog/articles/\">Articles</a><a href=\"/blog/releases/\">Releases</a></nav><section class=\"featured\"><span class=\"badge\">Latest</span><li class=\"post\"><time>", &*b_v510, "</time><span class=\"kind\">Release</span><a href=\"/blog/", &*b_v519, "/\">", &*b_v523, "</a><p>", &*b_v528, "</p></li></section><h2 class=\"year\">2026</h2><ul><li class=\"post\"><time>", &*b_v535, "</time><span class=\"kind\">Release</span><a href=\"/blog/", &*b_v544, "/\">", &*b_v548, "</a><p>", &*b_v553, "</p></li></ul></main></body></html>"]);
    let m_v606: US0 = escape_3(s_v19.clone());
    let b_v607: Rc<str> = markup_text_7(m_v606);
    let s_v611: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("i574n"); } LIT.with(|lit| lit.clone()) };
    let m_v612: US0 = escape_3(s_v611.clone());
    let b_v613: Rc<str> = markup_text_7(m_v612);
    let m_v616: US0 = escape_3(s_v4.clone());
    let b_v617: Rc<str> = markup_text_7(m_v616);
    let a_v619: Rc<str> = string_concat(&["<article><h1 class=\"post-title\">", &*b_v607, "</h1><p class=\"byline\">", &*b_v613, " &middot; ", &*b_v617, "</p>"]);
    let x_v620: i32 = 1i32;
    let b_v621: Rc<str> = format_real_8(x_v620);
    let v624: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Text"); } LIT.with(|lit| lit.clone()) };
    let v625: Rc<UH1> = Rc::new(UH1::UH1_Text(v624.clone()));
    let v626: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v627: Rc<UH2> = Rc::new(UH2::UH2_Cons(v625, v626));
    let m_v628: US0 = inlines_html_10(xs_v627);
    let b_v629: Rc<str> = markup_text_7(m_v628);
    let x_v632: i32 = 2i32;
    let b_v633: Rc<str> = format_real_8(x_v632);
    let v636: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Code"); } LIT.with(|lit| lit.clone()) };
    let v637: Rc<UH1> = Rc::new(UH1::UH1_Text(v636.clone()));
    let v638: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v639: Rc<UH2> = Rc::new(UH2::UH2_Cons(v637, v638));
    let m_v640: US0 = inlines_html_10(xs_v639);
    let b_v641: Rc<str> = markup_text_7(m_v640);
    let x_v644: i32 = 3i32;
    let b_v645: Rc<str> = format_real_8(x_v644);
    let v648: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Data"); } LIT.with(|lit| lit.clone()) };
    let v649: Rc<UH1> = Rc::new(UH1::UH1_Text(v648.clone()));
    let v650: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v651: Rc<UH2> = Rc::new(UH2::UH2_Cons(v649, v650));
    let m_v652: US0 = inlines_html_10(xs_v651);
    let b_v653: Rc<str> = markup_text_7(m_v652);
    let x_v656: i32 = 4i32;
    let b_v657: Rc<str> = format_real_8(x_v656);
    let v660: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Conclusion"); } LIT.with(|lit| lit.clone()) };
    let v661: Rc<UH1> = Rc::new(UH1::UH1_Text(v660.clone()));
    let v662: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v663: Rc<UH2> = Rc::new(UH2::UH2_Cons(v661, v662));
    let m_v664: US0 = inlines_html_10(xs_v663);
    let b_v665: Rc<str> = markup_text_7(m_v664);
    let items_v671: Rc<str> = string_concat(&["<li><a href=\"#section-", &*b_v621, "\">", &*b_v629, "</a></li><li><a href=\"#section-", &*b_v633, "\">", &*b_v641, "</a></li><li><a href=\"#section-", &*b_v645, "\">", &*b_v653, "</a></li><li><a href=\"#section-", &*b_v657, "\">", &*b_v665, "</a></li>"]);
    let v672: bool = &*items_v671 == "";
    let b_v676: Rc<str> = if v672 {
        let v673: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v673
    } else {
        let v675: Rc<str> = string_concat(&["<nav class=\"toc\"><p>On this page</p><ol>", &*items_v671, "</ol></nav>"]);
        v675
    };
    let v678: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("This post exercises the engine: every block kind appears at least once, and a test fails when one is missing."); } LIT.with(|lit| lit.clone()) };
    let v679: Rc<UH1> = Rc::new(UH1::UH1_Text(v678));
    let v680: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v681: Rc<UH2> = Rc::new(UH2::UH2_Cons(v679, v680));
    let m_v682: US0 = inlines_html_10(xs_v681);
    let b_v683: Rc<str> = markup_text_7(m_v682);
    let x_v686: i32 = 1i32;
    let b_v687: Rc<str> = format_real_8(x_v686);
    let v690: Rc<UH1> = Rc::new(UH1::UH1_Text(v624));
    let v691: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v692: Rc<UH2> = Rc::new(UH2::UH2_Cons(v690, v691));
    let m_v693: US0 = inlines_html_10(xs_v692);
    let b_v694: Rc<str> = markup_text_7(m_v693);
    let v697: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Paragraphs escape their text, so <tags> & ampersands print as written."); } LIT.with(|lit| lit.clone()) };
    let v698: Rc<UH1> = Rc::new(UH1::UH1_Text(v697));
    let v699: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v700: Rc<UH2> = Rc::new(UH2::UH2_Cons(v698, v699));
    let m_v701: US0 = inlines_html_10(xs_v700);
    let b_v702: Rc<str> = markup_text_7(m_v701);
    let s_v705: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("A note renders as an aside."); } LIT.with(|lit| lit.clone()) };
    let m_v706: US0 = escape_3(s_v705);
    let b_v707: Rc<str> = markup_text_7(m_v706);
    let x_v710: i32 = 2i32;
    let b_v711: Rc<str> = format_real_8(x_v710);
    let v714: Rc<UH1> = Rc::new(UH1::UH1_Text(v636));
    let v715: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v716: Rc<UH2> = Rc::new(UH2::UH2_Cons(v714, v715));
    let m_v717: US0 = inlines_html_10(xs_v716);
    let b_v718: Rc<str> = markup_text_7(m_v717);
    let s_v721: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("spiral"); } LIT.with(|lit| lit.clone()) };
    let m_v722: US0 = escape_3(s_v721);
    let b_v723: Rc<str> = markup_text_7(m_v722);
    let acc_v726: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v727: i32 = 0i32;
    let v728: i32 = method31(acc_v726.clone(), c, s_v727);
    let backend_v729: Rc<Vec<Rc<str>>> = Rc::new(acc_v726.borrow().clone());
    let items_v730: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v729).as_ref().clone());
    let s_v731: Rc<str> = Rc::<str>::from((*items_v730.borrow()).join(&*separator_v0));
    let m_v732: US0 = escape_3(s_v731);
    let a_v733: Rc<str> = markup_text_7(m_v732);
    let s_v736: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("pwsh scripts/build.ps1"); } LIT.with(|lit| lit.clone()) };
    let m_v737: US0 = escape_3(s_v736);
    let b_v738: Rc<str> = markup_text_7(m_v737);
    let s_v741: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("BLOG-OK blog/engine"); } LIT.with(|lit| lit.clone()) };
    let m_v742: US0 = escape_3(s_v741);
    let b_v743: Rc<str> = markup_text_7(m_v742);
    let x_v746: i32 = 3i32;
    let b_v747: Rc<str> = format_real_8(x_v746);
    let v750: Rc<UH1> = Rc::new(UH1::UH1_Text(v648));
    let v751: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v752: Rc<UH2> = Rc::new(UH2::UH2_Cons(v750, v751));
    let m_v753: US0 = inlines_html_10(xs_v752);
    let b_v754: Rc<str> = markup_text_7(m_v753);
    let v757: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Block"); } LIT.with(|lit| lit.clone()) };
    let v758: Rc<UH1> = Rc::new(UH1::UH1_Text(v757));
    let v759: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v760: Rc<UH2> = Rc::new(UH2::UH2_Cons(v758, v759));
    let m_v761: US0 = inlines_html_10(xs_v760);
    let b_v762: Rc<str> = markup_text_7(m_v761);
    let v767: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Renders as"); } LIT.with(|lit| lit.clone()) };
    let v768: Rc<UH1> = Rc::new(UH1::UH1_Text(v767));
    let v769: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v770: Rc<UH2> = Rc::new(UH2::UH2_Cons(v768, v769));
    let m_v771: US0 = inlines_html_10(xs_v770);
    let b_v772: Rc<str> = markup_text_7(m_v771);
    let v781: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Heading"); } LIT.with(|lit| lit.clone()) };
    let v782: Rc<UH1> = Rc::new(UH1::UH1_Text(v781));
    let v783: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v784: Rc<UH2> = Rc::new(UH2::UH2_Cons(v782, v783));
    let m_v785: US0 = inlines_html_10(xs_v784);
    let b_v786: Rc<str> = markup_text_7(m_v785);
    let v791: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("an h2 with a section anchor and a table of contents entry"); } LIT.with(|lit| lit.clone()) };
    let v792: Rc<UH1> = Rc::new(UH1::UH1_Text(v791));
    let v793: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v794: Rc<UH2> = Rc::new(UH2::UH2_Cons(v792, v793));
    let m_v795: US0 = inlines_html_10(xs_v794);
    let b_v796: Rc<str> = markup_text_7(m_v795);
    let v805: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Table"); } LIT.with(|lit| lit.clone()) };
    let v806: Rc<UH1> = Rc::new(UH1::UH1_Text(v805));
    let v807: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v808: Rc<UH2> = Rc::new(UH2::UH2_Cons(v806, v807));
    let m_v809: US0 = inlines_html_10(xs_v808);
    let b_v810: Rc<str> = markup_text_7(m_v809);
    let v815: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("a table with a head row and escaped cells"); } LIT.with(|lit| lit.clone()) };
    let v816: Rc<UH1> = Rc::new(UH1::UH1_Text(v815));
    let v817: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v818: Rc<UH2> = Rc::new(UH2::UH2_Cons(v816, v817));
    let m_v819: US0 = inlines_html_10(xs_v818);
    let b_v820: Rc<str> = markup_text_7(m_v819);
    let x_v833: i32 = 4i32;
    let b_v834: Rc<str> = format_real_8(x_v833);
    let v837: Rc<UH1> = Rc::new(UH1::UH1_Text(v660));
    let v838: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v839: Rc<UH2> = Rc::new(UH2::UH2_Cons(v837, v838));
    let m_v840: US0 = inlines_html_10(xs_v839);
    let b_v841: Rc<str> = markup_text_7(m_v840);
    let v844: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Real posts live in the repositories they describe; this one only shows the machinery."); } LIT.with(|lit| lit.clone()) };
    let v845: Rc<UH1> = Rc::new(UH1::UH1_Text(v844));
    let v846: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v847: Rc<UH2> = Rc::new(UH2::UH2_Cons(v845, v846));
    let m_v848: US0 = inlines_html_10(xs_v847);
    let b_v849: Rc<str> = markup_text_7(m_v848);
    let m_v866: US0 = escape_3(s_v19.clone());
    let b_v867: Rc<str> = markup_text_7(m_v866);
    let s_v870: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("https://i574n.github.io/blog/showcase/"); } LIT.with(|lit| lit.clone()) };
    let m_v871: US0 = escape_3(s_v870);
    let canonical_v872: Rc<str> = markup_text_7(m_v871);
    let m_v873: US0 = escape_3(s_v25.clone());
    let b_v874: Rc<str> = markup_text_7(m_v873);
    let m_v883: US0 = escape_3(s_v19);
    let b_v884: Rc<str> = markup_text_7(m_v883);
    let m_v888: US0 = escape_3(s_v25);
    let b_v889: Rc<str> = markup_text_7(m_v888);
    let a_v892: Rc<str> = string_concat(&["<meta name=\"description\" content=\"", &*b_v874, "\"><link rel=\"canonical\" href=\"", &*canonical_v872, "\"><link rel=\"alternate\" type=\"application/rss+xml\" title=\"Spiral Blog\" href=\"/blog/rss.xml\"><meta property=\"og:title\" content=\"", &*b_v884, "\"><meta property=\"og:description\" content=\"", &*b_v889, "\">"]);
    let m_v893: US0 = escape_3(canonical_v872);
    let b_v894: Rc<str> = markup_text_7(m_v893);
    let s_v898: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("article"); } LIT.with(|lit| lit.clone()) };
    let m_v899: US0 = escape_3(s_v898.clone());
    let b_v900: Rc<str> = markup_text_7(m_v899);
    let backend_v912: Rc<str> = string_concat(&["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>", &*b_v867, "</title>", &*a_v892, "<meta property=\"og:url\" content=\"", &*b_v894, "\"><meta property=\"og:type\" content=\"", &*b_v900, "\"><link rel=\"stylesheet\" href=\"/blog/style.css\"></head><body><header><a class=\"home\" href=\"/blog/\">Spiral Blog</a></header><main>", &*a_v619, &*b_v676, "<p>", &*b_v683, "</p><h2 id=\"section-", &*b_v687, "\">", &*b_v694, "</h2><p>", &*b_v702, "</p><aside class=\"note\">", &*b_v707, "</aside><h2 id=\"section-", &*b_v711, "\">", &*b_v718, "</h2><pre><code class=\"language-", &*b_v723, "\">", &*a_v733, "</code></pre><pre class=\"terminal\"><code><span class=\"prompt\">$ </span>", &*b_v738, "\n", &*b_v743, "</code></pre><h2 id=\"section-", &*b_v747, "\">", &*b_v754, "</h2><table><thead><tr><th>", &*b_v762, "</th><th>", &*b_v772, "</th></tr></thead><tbody><tr><td>", &*b_v786, "</td><td>", &*b_v796, "</td></tr><tr><td>", &*b_v810, "</td><td>", &*b_v820, "</td></tr></tbody></table><hr class=\"section-rule\"><h2 id=\"section-", &*b_v834, "\">", &*b_v841, "</h2><p>", &*b_v849, "</p></article></main></body></html>"]);
    let m_v913: US0 = escape_3(s_v70.clone());
    let b_v914: Rc<str> = markup_text_7(m_v913);
    let m_v918: US0 = escape_3(s_v611);
    let b_v919: Rc<str> = markup_text_7(m_v918);
    let m_v922: US0 = escape_3(s_v4);
    let b_v923: Rc<str> = markup_text_7(m_v922);
    let v927: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Release entries share the article layout and get a Release label in the index."); } LIT.with(|lit| lit.clone()) };
    let v928: Rc<UH1> = Rc::new(UH1::UH1_Text(v927));
    let v929: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let xs_v930: Rc<UH2> = Rc::new(UH2::UH2_Cons(v928, v929));
    let m_v931: US0 = inlines_html_10(xs_v930);
    let b_v932: Rc<str> = markup_text_7(m_v931);
    let m_v938: US0 = escape_3(s_v70.clone());
    let b_v939: Rc<str> = markup_text_7(m_v938);
    let s_v942: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("https://i574n.github.io/blog/showcase-release/"); } LIT.with(|lit| lit.clone()) };
    let m_v943: US0 = escape_3(s_v942);
    let canonical_v944: Rc<str> = markup_text_7(m_v943);
    let m_v945: US0 = escape_3(s_v76.clone());
    let b_v946: Rc<str> = markup_text_7(m_v945);
    let m_v955: US0 = escape_3(s_v70);
    let b_v956: Rc<str> = markup_text_7(m_v955);
    let m_v960: US0 = escape_3(s_v76);
    let b_v961: Rc<str> = markup_text_7(m_v960);
    let a_v964: Rc<str> = string_concat(&["<meta name=\"description\" content=\"", &*b_v946, "\"><link rel=\"canonical\" href=\"", &*canonical_v944, "\"><link rel=\"alternate\" type=\"application/rss+xml\" title=\"Spiral Blog\" href=\"/blog/rss.xml\"><meta property=\"og:title\" content=\"", &*b_v956, "\"><meta property=\"og:description\" content=\"", &*b_v961, "\">"]);
    let m_v965: US0 = escape_3(canonical_v944);
    let b_v966: Rc<str> = markup_text_7(m_v965);
    let m_v970: US0 = escape_3(s_v898);
    let b_v971: Rc<str> = markup_text_7(m_v970);
    let backend_v983: Rc<str> = string_concat(&["<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>", &*b_v939, "</title>", &*a_v964, "<meta property=\"og:url\" content=\"", &*b_v966, "\"><meta property=\"og:type\" content=\"", &*b_v971, "\"><link rel=\"stylesheet\" href=\"/blog/style.css\"></head><body><header><a class=\"home\" href=\"/blog/\">Spiral Blog</a></header><main><article><h1 class=\"post-title\">", &*b_v914, "</h1><p class=\"byline\">", &*b_v919, " &middot; ", &*b_v923, "</p><p>", &*b_v932, "</p></article></main></body></html>"]);
    let a_v984: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("dist"); } LIT.with(|lit| lit.clone()) };
    let b_v985: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("index.html"); } LIT.with(|lit| lit.clone()) };
    let target_v986: Rc<str> = method32(a_v984.clone(), b_v985);
    let mut backend_v987: Option<Rc<str>> = directory_get_parent_34(target_v986.clone());
    let value_v989: Rc<str> = a_v984.clone();
    let v990: Rc<str> = backend_v987.unwrap_or(value_v989);
    let v992: Result<(), std::io::Error> = std::fs::create_dir_all(&*v990);
    v992.unwrap();
    std::fs::write(&*target_v986, &*index_page).unwrap();
    let b_v995: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("style.css"); } LIT.with(|lit| lit.clone()) };
    let target_v996: Rc<str> = method32(a_v984.clone(), b_v995);
    let mut backend_v997: Option<Rc<str>> = directory_get_parent_34(target_v996.clone());
    let value_v999: Rc<str> = a_v984.clone();
    let v1000: Rc<str> = backend_v997.unwrap_or(value_v999);
    let v1002: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1000);
    v1002.unwrap();
    std::fs::write(&*target_v996, &*stylesheet).unwrap();
    let b_v1005: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("rss.xml"); } LIT.with(|lit| lit.clone()) };
    let target_v1006: Rc<str> = method32(a_v984.clone(), b_v1005);
    let mut backend_v1007: Option<Rc<str>> = directory_get_parent_34(target_v1006.clone());
    let value_v1009: Rc<str> = a_v984.clone();
    let v1010: Rc<str> = backend_v1007.unwrap_or(value_v1009);
    let v1012: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1010);
    v1012.unwrap();
    std::fs::write(&*target_v1006, &*feed).unwrap();
    let b_v1015: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("articles/index.html"); } LIT.with(|lit| lit.clone()) };
    let target_v1016: Rc<str> = method32(a_v984.clone(), b_v1015);
    let mut backend_v1017: Option<Rc<str>> = directory_get_parent_34(target_v1016.clone());
    let value_v1019: Rc<str> = a_v984.clone();
    let v1020: Rc<str> = backend_v1017.unwrap_or(value_v1019);
    let v1022: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1020);
    v1022.unwrap();
    std::fs::write(&*target_v1016, &*articles_page).unwrap();
    let b_v1025: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("releases/index.html"); } LIT.with(|lit| lit.clone()) };
    let target_v1026: Rc<str> = method32(a_v984.clone(), b_v1025);
    let mut backend_v1027: Option<Rc<str>> = directory_get_parent_34(target_v1026.clone());
    let value_v1029: Rc<str> = a_v984.clone();
    let v1030: Rc<str> = backend_v1027.unwrap_or(value_v1029);
    let v1032: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1030);
    v1032.unwrap();
    std::fs::write(&*target_v1026, &*releases_page).unwrap();
    let b_v1035: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("showcase/index.html"); } LIT.with(|lit| lit.clone()) };
    let target_v1036: Rc<str> = method32(a_v984.clone(), b_v1035);
    let mut backend_v1037: Option<Rc<str>> = directory_get_parent_34(target_v1036.clone());
    let value_v1039: Rc<str> = a_v984.clone();
    let v1040: Rc<str> = backend_v1037.unwrap_or(value_v1039);
    let v1042: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1040);
    v1042.unwrap();
    std::fs::write(&*target_v1036, &*backend_v912).unwrap();
    let b_v1045: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("showcase-release/index.html"); } LIT.with(|lit| lit.clone()) };
    let target_v1046: Rc<str> = method32(a_v984.clone(), b_v1045);
    let mut backend_v1047: Option<Rc<str>> = directory_get_parent_34(target_v1046.clone());
    let value_v1049: Rc<str> = a_v984;
    let v1050: Rc<str> = backend_v1047.unwrap_or(value_v1049);
    let v1052: Result<(), std::io::Error> = std::fs::create_dir_all(&*v1050);
    v1052.unwrap();
    std::fs::write(&*target_v1046, &*backend_v983).unwrap();
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
