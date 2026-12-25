#![no_std]
#![no_main]
use core::{arch::{asm,global_asm},panic::PanicInfo};
#[cfg(target_arch="aarch64")]
global_asm!(".global _start", "_start:", "mov x0, sp", "bl run", "brk #0");
#[cfg(target_arch="x86_64")]
global_asm!(".global _start", "_start:", "mov rdi, rsp", "and rsp, -16", "call run", "ud2");
#[cfg(target_arch="aarch64")]
const N:[usize;9]=[63,64,56,57,61,29,93,49,291];
#[cfg(target_arch="x86_64")]
const N:[usize;9]=[0,1,257,3,217,16,60,80,332];
unsafe fn sc(n:usize,a:usize,b:usize,c:usize,d:usize,e:usize)->isize {
 #[cfg(target_arch="aarch64")] {let mut r=a; asm!("svc 0",in("x8") n,inlateout("x0") r,in("x1") b,in("x2") c,in("x3") d,in("x4") e,options(nostack));r as isize}
 #[cfg(target_arch="x86_64")] {let r:isize;asm!("syscall",inlateout("rax") n=>r,in("rdi") a,in("rsi") b,in("rdx") c,in("r10") d,in("r8") e,lateout("rcx") _,lateout("r11") _,options(nostack));r}
}
fn call(i:usize,a:usize,b:usize,c:usize)->isize{unsafe{sc(N[i],a,b,c,0,0)}}
fn out(s:&[u8]){let mut p=0;while p<s.len(){let n=call(1,1,s[p..].as_ptr() as usize,s.len()-p);if n<=0{break}p+=n as usize;}}
fn num(mut n:u64){let mut b=[0u8;20];let mut i=20;loop{i-=1;b[i]=b'0'+(n%10) as u8;n/=10;if n==0{break}}out(&b[i..]);}
fn safe(s:&[u8],max:usize){for &c in s.iter().take(max){out(&[if c>=32&&c<127{c}else{b'?'}]);}}
fn exit()->!{call(6,0,0,0);loop{core::hint::spin_loop()}}
#[panic_handler]fn panic(_: &PanicInfo)->!{out(b"\x1b[0m\x1b[?25h\x1b[?1049l");exit()}
#[cfg(target_arch="aarch64")]
const DIR:usize=0x4000;
#[cfg(target_arch="x86_64")]
const DIR:usize=0x10000;
#[cfg(target_arch="aarch64")]
const NOFOLLOW:usize=0x8000;
#[cfg(target_arch="x86_64")]
const NOFOLLOW:usize=0x20000;

// TREEFM_V020_ACTION_KEYS: Linux syscalls used by Enter/d/D actions.
const ACTION_AT_FDCWD:usize=(-100isize) as usize;
#[cfg(target_arch="aarch64")]
const ACTION_RENAMEAT2:usize=276;
#[cfg(target_arch="x86_64")]
const ACTION_RENAMEAT2:usize=316;
#[cfg(target_arch="aarch64")]
const ACTION_MKDIRAT:usize=34;
#[cfg(target_arch="x86_64")]
const ACTION_MKDIRAT:usize=258;
#[cfg(target_arch="aarch64")]
const ACTION_UNLINKAT:usize=35;
#[cfg(target_arch="x86_64")]
const ACTION_UNLINKAT:usize=263;

#[no_mangle]
unsafe extern "C" fn memset(
    dst:*mut core::ffi::c_void,
    value:i32,
    n:usize
)->*mut core::ffi::c_void {
    let p=dst.cast::<u8>();
    for i in 0..n {
        core::ptr::write_volatile(p.add(i),value as u8);
    }
    dst
}

#[no_mangle]
unsafe extern "C" fn memcpy(
    dst:*mut core::ffi::c_void,
    src:*const core::ffi::c_void,
    n:usize
)->*mut core::ffi::c_void {
    let p=dst.cast::<u8>();
    let q=src.cast::<u8>();

    for i in 0..n {
        core::ptr::write_volatile(
            p.add(i),
            core::ptr::read_volatile(q.add(i))
        );
    }

    dst
}

#[no_mangle]
unsafe extern "C" fn memmove(
    dst:*mut core::ffi::c_void,
    src:*const core::ffi::c_void,
    n:usize
)->*mut core::ffi::c_void {
    let p=dst.cast::<u8>();
    let q=src.cast::<u8>();

    if p as usize<=q as usize {
        memcpy(dst,src,n);
    }else{
        for i in (0..n).rev() {
            core::ptr::write_volatile(
                p.add(i),
                core::ptr::read_volatile(q.add(i))
            );
        }
    }

    dst
}

#[no_mangle]
unsafe extern "C" fn memcmp(
    a:*const core::ffi::c_void,
    b:*const core::ffi::c_void,
    n:usize
)->i32 {
    let a=a.cast::<u8>();
    let b=b.cast::<u8>();

    for i in 0..n {
        let x=core::ptr::read_volatile(a.add(i));
        let y=core::ptr::read_volatile(b.add(i));

        if x!=y {
            return x as i32-y as i32;
        }
    }

    0
}

#[no_mangle]
unsafe extern "C" fn bcmp(
    a:*const core::ffi::c_void,
    b:*const core::ffi::c_void,
    n:usize
)->i32 {
    memcmp(a,b,n)
}


fn open(p:&[u8],flags:usize)->isize{call(2,(-100isize) as usize,p.as_ptr() as usize,flags)}
fn pos(y:usize,x:usize){out(b"\x1b[");num(y as u64);out(b";");num(x as u64);out(b"H")}
fn u32at(b:&[u8],i:usize)->u32{u32::from_ne_bytes([b[i],b[i+1],b[i+2],b[i+3]])}
fn u64at(b:&[u8],i:usize)->u64{u64::from_ne_bytes([b[i],b[i+1],b[i+2],b[i+3],b[i+4],b[i+5],b[i+6],b[i+7]])}



#[cfg(target_arch="aarch64")]
const PROC:[usize;5]=[220,221,260,172,62];

#[cfg(target_arch="x86_64")]
const PROC:[usize;5]=[56,59,61,39,8];

fn decimal(mut n:usize,b:&mut [u8])->usize {
    let mut tmp=[0u8;20];
    let mut i=20;
    loop {
        i-=1;
        tmp[i]=b'0'+(n%10) as u8;
        n/=10;
        if n==0 {break}
    }
    let len=20-i;
    b[..len].copy_from_slice(&tmp[i..]);
    len
}

fn pair(x:usize,y:usize,b:&mut [u8]) {
    let n=decimal(x,b);
    b[n]=b',';
    let m=decimal(y,&mut b[n+1..]);
    b[n+m+1]=0;
}

fn resource_id()->[u8;24] {
    let mut b=[0u8;24];
    let pid=unsafe{sc(PROC[3],0,0,0,0,0)};
    decimal((pid as usize & 0x3fffffff)+10000,&mut b);
    b
}

fn read_exact(fd:isize,b:&mut [u8])->bool {
    let mut i=0;
    while i<b.len() {
        let n=call(0,fd as usize,
            b[i..].as_mut_ptr() as usize,b.len()-i);
        if n == -4 {continue}
        if n<=0 {return false}
        i+=n as usize;
    }
    true
}

fn seek(fd:isize,n:usize,mode:usize)->bool {
    unsafe{sc(PROC[4],fd as usize,n,mode,0,0)>=0}
}

fn dimensions_fd(fd:isize)->Option<(usize,usize)> {
    let mut b=[0u8;24];

    if !read_exact(fd,&mut b[..10]) {
        return None
    }

    if &b[..8]==b"\x89PNG\r\n\x1a\n" {
        if !read_exact(fd,&mut b[10..]) {
            return None
        }
        if &b[12..16]!=b"IHDR" {
            return None
        }
        return Some((
            u32::from_be_bytes(b[16..20].try_into().ok()?) as usize,
            u32::from_be_bytes(b[20..24].try_into().ok()?) as usize
        ))
    }

    if &b[..6]==b"GIF87a" || &b[..6]==b"GIF89a" {
        return Some((
            u16::from_le_bytes([b[6],b[7]]) as usize,
            u16::from_le_bytes([b[8],b[9]]) as usize
        ))
    }

    if b[..2]!=[255,216] || !seek(fd,2,0) {
        return None
    }

    let mut a=[0u8;1];

    for _ in 0..4096 {
        if !read_exact(fd,&mut a) || a[0]!=255 {
            return None
        }

        loop {
            if !read_exact(fd,&mut a) {
                return None
            }
            if a[0]!=255 {break}
        }

        let m=a[0];

        if m==0xd9 || m==0xda {return None}
        if m==1 || (0xd0..=0xd7).contains(&m) {
            continue
        }

        let mut l=[0u8;2];

        if !read_exact(fd,&mut l) {
            return None
        }

        let len=u16::from_be_bytes(l) as usize;
        if len<2 {return None}

        if matches!(m,0xc0..=0xc3|0xc5..=0xc7|
                      0xc9..=0xcb|0xcd..=0xcf) {
            let mut d=[0u8;5];
            if len<7 || !read_exact(fd,&mut d) {
                return None
            }
            return Some((
                u16::from_be_bytes([d[3],d[4]]) as usize,
                u16::from_be_bytes([d[1],d[2]]) as usize
            ))
        }

        if !seek(fd,len-2,1) {return None}
    }

    None
}

fn image_dimensions(path:&[u8])->Option<(usize,usize)> {
    let fd=open(path,0x800|NOFOLLOW);
    if fd<0 {return None}
    let d=dimensions_fd(fd);
    call(3,fd as usize,0,0);
    d.filter(|&(w,h)|w>0 && h>0)
}

fn qgsp_run(env:*const usize,args:&[*const u8])->bool {
    unsafe {
        let pid=sc(PROC[0],17,0,0,0,0);

        if pid==0 {
            sc(PROC[1],
                b"/bin/sh\0".as_ptr() as usize,
                args.as_ptr() as usize,
                env as usize,0,0);

            sc(N[6],127,0,0,0,0);
            loop {core::hint::spin_loop()}
        }

        if pid<0 {return false}

        let mut status=0i32;

        loop {
            let r=sc(PROC[2],pid as usize,
                &mut status as *mut i32 as usize,0,0,0);

            if r == -4 {continue}
            return r==pid && status==0
        }
    }
}

fn qgsp_clear(env:*const usize) {
    let id=resource_id();

    let args=[
        b"sh\0".as_ptr(),
        b"-c\0".as_ptr(),
        b"exec qgsp --kill \"$1\" </dev/null >/dev/null 2>&1\0".as_ptr(),
        b"treefm-lite\0".as_ptr(),
        id.as_ptr(),
        core::ptr::null()
    ];

    qgsp_run(env,&args);
}

fn cell_override(env:*const usize,key:&[u8],fallback:usize)->usize {
    unsafe {
        let mut e=env;
        while *e!=0 {
            let p=*e as *const u8;
            let mut i=0;
            while i<key.len() && *p.add(i)==key[i] {
                i+=1;
            }
            if i==key.len() {
                let mut n=0usize;
                loop {
                    let c=*p.add(i);
                    if c==0 {break}
                    if !c.is_ascii_digit() {return fallback}
                    n=n*10+(c-b'0') as usize;
                    if n>256 {return fallback}
                    i+=1;
                }
                if n>0 {return n}
                return fallback
            }
            e=e.add(1);
        }
    }
    fallback
}

fn qgsp_preview(
    env:*const usize,
    path:&[u8],
    plen:usize,
    ws:&[u16;4],
    mid:usize
)->bool {
    let name=&path[..plen];

    let ext=name.iter().rposition(|&x|x==b'.')
        .map(|i|&name[i..]).unwrap_or(b"");

    let gif=ext.eq_ignore_ascii_case(b".gif");
    let png=ext.eq_ignore_ascii_case(b".png");
    let jpeg=ext.eq_ignore_ascii_case(b".jpg")
        || ext.eq_ignore_ascii_case(b".jpeg");

    if !(gif||png||jpeg) {return false}

    let Some((iw,ih))=image_dimensions(path) else {
        return false
    };

    let cw=cell_override(env,b"TREEFM_CELL_WIDTH=",
        if ws[2]>0 {
            ((ws[2] as usize)/(ws[1] as usize).max(1)).max(1)
        }else{8});

    let ch=cell_override(env,b"TREEFM_CELL_HEIGHT=",
        if ws[3]>0 {
            ((ws[3] as usize)/(ws[0] as usize).max(1)).max(1)
        }else{16});

    let mut cord=[0u8;48];
    let mut size=[0u8;48];

    pair((mid+2)*cw,6*ch,&mut cord);
    pair(iw,ih,&mut size);

    let id=resource_id();

    pos(5,mid+2);
    out(CYAN);
    num(iw as u64);
    out(b" x ");
    num(ih as u64);
    out(b" px");out(RESET);

    let cmd=if gif {
        b"exec qgsp --gif \"$1\" --cord \"$2\" --size \"$3\" --id \"$4\" --loop </dev/null >/dev/null 2>>/tmp/treefm-qgsp.log\0".as_ptr()
    }else if png {
        b"exec qgsp --png \"$1\" --cord \"$2\" --size \"$3\" --id \"$4\" </dev/null >/dev/null 2>>/tmp/treefm-qgsp.log\0".as_ptr()
    }else{
        b"exec qgsp --jpeg \"$1\" --cord \"$2\" --size \"$3\" --id \"$4\" </dev/null >/dev/null 2>>/tmp/treefm-qgsp.log\0".as_ptr()
    };

    let args=[
        b"sh\0".as_ptr(),
        b"-c\0".as_ptr(),
        cmd,
        b"treefm-lite\0".as_ptr(),
        path.as_ptr(),
        cord.as_ptr(),
        size.as_ptr(),
        id.as_ptr(),
        core::ptr::null()
    ];

    let ok=qgsp_run(env,&args);

    if !ok {
        qgsp_clear(env);
        pos(6,mid+2);
        out(RED);out(b"QGSP failed");out(RESET);
    }

    ok
}


const WHITE:&[u8]=b"\x1b[38;2;238;238;238m";
const BLUE:&[u8]=b"\x1b[38;2;114;183;255m";
const GREEN:&[u8]=b"\x1b[38;2;129;217;155m";
const ORANGE:&[u8]=b"\x1b[38;2;239;166;107m";
const PURPLE:&[u8]=b"\x1b[38;2;201;156;245m";
const PINK:&[u8]=b"\x1b[38;2;241;139;185m";
const YELLOW:&[u8]=b"\x1b[38;2;230;196;110m";
const CYAN:&[u8]=b"\x1b[38;2;112;215;223m";
const GRAY:&[u8]=b"\x1b[38;2;119;119;119m";
const RED:&[u8]=b"\x1b[38;2;248;113;113m";
const RESET:&[u8]=b"\x1b[0m";

fn extension(name:&[u8])->&[u8] {
    name.iter().rposition(|&b|b==b'.')
        .map(|i|&name[i..]).unwrap_or(b"")
}

fn has_ext(ext:&[u8],list:&[&[u8]])->bool {
    list.iter().any(|e|ext.eq_ignore_ascii_case(e))
}

fn file_color(name:&[u8],typ:u8,path:&[u8])->&'static [u8] {
    if name==b"Trash" {return RED}
    if typ==10 {return CYAN}
    if name.first()==Some(&b'.') {return GRAY}
    if typ==4 {return BLUE}

    let ext=extension(name);

    if has_ext(ext,&[
        b".gif",b".mp4",b".mkv",b".webm",
        b".mov",b".avi"
    ]) {return PINK}

    if has_ext(ext,&[
        b".png",b".jpg",b".jpeg",b".webp",
        b".bmp",b".svg",b".ico",b".tiff"
    ]) {return PURPLE}

    if has_ext(ext,&[
        b".zip",b".tar",b".gz",b".xz",
        b".bz2",b".7z",b".rar",b".zst",b".qa"
    ]) {return YELLOW}

    if has_ext(ext,&[
        b".sh",b".bash",b".zsh",b".fish",
        b".appimage",b".exe"
    ]) {return GREEN}

    if typ==8 {
        let mut st=[0u8;256];
        let rc=unsafe {
            sc(N[8],(-100isize) as usize,
                path.as_ptr() as usize,
                0x100,0x2,st.as_mut_ptr() as usize)
        };

        if rc==0 {
            let mode=u16::from_ne_bytes([st[28],st[29]]);
            if mode&0o111!=0 {return GREEN}
        }
    }

    if has_ext(ext,&[
        b".rs",b".c",b".h",b".cpp",b".hpp",
        b".py",b".lua",b".go",b".java",
        b".js",b".ts",b".html",b".css",
        b".zig",b".asm",b".s",b".toml",
        b".json",b".yaml",b".yml"
    ]) {return ORANGE}

    WHITE
}

fn trash_path(
    env:*const usize,
    home:&[u8],
    out:&mut [u8]
)->usize {
    let mut n=0usize;

    unsafe {
        let mut e=env;
        let key=b"XDG_DATA_HOME=";

        while *e!=0 {
            let p=*e as *const u8;

            if (0..key.len()).all(|i|*p.add(i)==key[i])
                && *p.add(key.len())==b'/' {
                while n<out.len()-32 {
                    let c=*p.add(key.len()+n);
                    if c==0 {break}
                    out[n]=c;
                    n+=1;
                }
                break
            }

            e=e.add(1);
        }
    }

    if n==0 {
        n=home.len().min(out.len()-32);
        out[..n].copy_from_slice(&home[..n]);

        let suffix=b"/.local/share";
        out[n..n+suffix.len()].copy_from_slice(suffix);
        n+=suffix.len();
    }

    while n>1 && out[n-1]==b'/' {n-=1}

    let suffix=b"/Trash/files";
    out[n..n+suffix.len()].copy_from_slice(suffix);
    n+=suffix.len();
    out[n]=0;
    n
}


fn action_set_status(t:&mut Tree,message:&[u8]) {
    let n=message.len().min(t.status.len());
    t.status[..n].copy_from_slice(&message[..n]);
    t.status_len=n;
}

fn action_mkdirs(path:&[u8]) {
    let len=path.iter().position(|&c|c==0).unwrap_or(path.len());
    if len==0 || len>=4095 {return}
    let mut p=[0u8;4096];
    p[..len].copy_from_slice(&path[..len]);
    p[len]=0;

    for i in 1..=len {
        if i==len || p[i]==b'/' {
            let saved=p[i];
            p[i]=0;
            unsafe {sc(ACTION_MKDIRAT,ACTION_AT_FDCWD,p.as_ptr() as usize,0o700,0,0);}
            p[i]=saved;
        }
    }
}

fn action_unlink(path:&[u8],flags:usize)->isize {
    unsafe {sc(ACTION_UNLINKAT,ACTION_AT_FDCWD,path.as_ptr() as usize,flags,0,0)}
}

fn action_write_all(fd:isize,data:&[u8])->bool {
    let mut i=0usize;
    while i<data.len() {
        let n=call(1,fd as usize,data[i..].as_ptr() as usize,data.len()-i);
        if n == -4 {continue}
        if n<=0 {return false}
        i+=n as usize;
    }
    true
}

fn action_write_trash_info(
    info:&[u8],
    source:&[u8],
    source_len:usize,
    home:&[u8],
    home_len:usize
)->isize {
    // Reserve the .trashinfo name atomically so concurrent moves cannot overwrite it.
    let fd=unsafe {
        sc(N[2],ACTION_AT_FDCWD,info.as_ptr() as usize,
            1|0x40|0x80|0x80000,0o600,0)
    };
    if fd<0 {return fd}

    let mut data=[0u8;16384];
    let header=b"[Trash Info]\nPath=";
    let mut n=header.len();
    data[..n].copy_from_slice(header);

    // Home-trash entries use a path relative to $HOME; other entries use an absolute path.
    let (path,path_len)=if source_len>home_len
        && source[..home_len]==home[..home_len]
        && source[home_len]==b'/' {
        (&source[home_len+1..source_len],source_len-home_len-1)
    }else{
        (&source[..source_len],source_len)
    };

    let hex=b"0123456789ABCDEF";
    for &c in &path[..path_len] {
        let safe=c.is_ascii_alphanumeric() || matches!(c,b'/'|b'-'|b'_'|b'.'|b'~');
        if safe {
            if n>=data.len() {call(3,fd as usize,0,0);action_unlink(info,0);return -5}
            data[n]=c;
            n+=1;
        }else{
            if n+3>data.len() {call(3,fd as usize,0,0);action_unlink(info,0);return -5}
            data[n]=b'%';
            data[n+1]=hex[(c>>4) as usize];
            data[n+2]=hex[(c&15) as usize];
            n+=3;
        }
    }
    if n>=data.len() {call(3,fd as usize,0,0);action_unlink(info,0);return -5}
    data[n]=b'\n';
    n+=1;

    let ok=action_write_all(fd,&data[..n]);
    call(3,fd as usize,0,0);
    if !ok {action_unlink(info,0);return -5;}
    0
}

fn action_is_in_trash(path:&[u8],len:usize,trash:&[u8],trash_len:usize)->bool {
    len>=trash_len
        && path[..trash_len]==trash[..trash_len]
        && (len==trash_len || path[trash_len]==b'/')
}

fn action_remove_trash_info(
    trash:&[u8],trash_len:usize,
    source:&[u8],source_len:usize
) {
    if !action_is_in_trash(source,source_len,trash,trash_len)
        || source_len<=trash_len+1 {
        return
    }
    let relative=&source[trash_len+1..source_len];
    // Only top-level Trash entries have their own .trashinfo record.
    if relative.contains(&b'/') {return}

    let prefix_len=trash_len.saturating_sub(5);
    let mut info=[0u8;4096];
    let suffix=b".trashinfo";
    let info_len=prefix_len+4+1+relative.len()+suffix.len();
    if info_len+1>info.len() {return}
    info[..prefix_len].copy_from_slice(&trash[..prefix_len]);
    info[prefix_len..prefix_len+4].copy_from_slice(b"info");
    info[prefix_len+4]=b'/';
    let base_start=prefix_len+5;
    info[base_start..base_start+relative.len()].copy_from_slice(relative);
    info[base_start+relative.len()..info_len].copy_from_slice(suffix);
    info[info_len]=0;
    action_unlink(&info[..info_len+1],0);
}

fn action_move_to_trash(
    home:&[u8],home_len:usize,
    trash:&[u8],trash_len:usize,
    source:&[u8],source_len:usize
)->bool {
    if source_len<=1 || trash_len<5
        || action_is_in_trash(source,source_len,trash,trash_len) {
        return false
    }

    let base_start=source[..source_len].iter()
        .rposition(|&c|c==b'/').map(|i|i+1).unwrap_or(0);
    if base_start>=source_len {return false}
    let base=&source[base_start..source_len];
    // Keep room for collision suffixes while respecting NAME_MAX.
    if base.is_empty() || base.len()>220 {return false}

    let mut info_dir=[0u8;4096];
    let prefix_len=trash_len-5; // Remove "files" but retain the preceding slash.
    if prefix_len+5>=info_dir.len() {return false}
    info_dir[..prefix_len].copy_from_slice(&trash[..prefix_len]);
    info_dir[prefix_len..prefix_len+4].copy_from_slice(b"info");
    let info_dir_len=prefix_len+4;
    info_dir[info_dir_len]=0;

    action_mkdirs(trash);
    action_mkdirs(&info_dir[..info_dir_len+1]);

    for attempt in 0..10000usize {
        let mut name=[0u8;256];
        name[..base.len()].copy_from_slice(base);
        let mut name_len=base.len();
        if attempt>0 {
            name[name_len]=b'.';
            name_len+=1;
            name_len+=decimal(attempt,&mut name[name_len..]);
        }

        let mut dest=[0u8;4096];
        let dest_len=trash_len+1+name_len;
        if dest_len+1>dest.len() {return false}
        dest[..trash_len].copy_from_slice(&trash[..trash_len]);
        dest[trash_len]=b'/';
        dest[trash_len+1..dest_len].copy_from_slice(&name[..name_len]);
        dest[dest_len]=0;

        let suffix=b".trashinfo";
        let info_len=info_dir_len+1+name_len+suffix.len();
        if info_len+1>4096 {return false}
        let mut info=[0u8;4096];
        info[..info_dir_len].copy_from_slice(&info_dir[..info_dir_len]);
        info[info_dir_len]=b'/';
        info[info_dir_len+1..info_dir_len+1+name_len].copy_from_slice(&name[..name_len]);
        info[info_dir_len+1+name_len..info_len].copy_from_slice(suffix);
        info[info_len]=0;

        let info_result=action_write_trash_info(
            &info[..info_len+1],source,source_len,home,home_len
        );
        if info_result == -17 {continue}
        if info_result < 0 {return false}

        let moved=unsafe {
            sc(ACTION_RENAMEAT2,ACTION_AT_FDCWD,source.as_ptr() as usize,
                ACTION_AT_FDCWD,dest.as_ptr() as usize,1)
        };
        if moved==0 {return true}

        action_unlink(&info[..info_len+1],0);
        if moved == -17 {continue}
        // EXDEV (cross-filesystem) and all other failures fail safely; no copy is attempted.
        return false
    }
    false
}

fn action_remove_selected(path:&mut [u8;4096],len:usize)->bool {
    if len<=1 || len>=4095 {return false}
    let slash=path[..len].iter().rposition(|&c|c==b'/').unwrap_or(0);
    let parent_len=if slash==0 {1}else{slash};
    let mut parent=[0u8;4096];
    parent[..parent_len].copy_from_slice(&path[..parent_len]);
    parent[parent_len]=0;

    let mut parent_stat=[0u8;256];
    let mut target_stat=[0u8;256];
    let parent_rc=unsafe {
        sc(N[8],ACTION_AT_FDCWD,parent.as_ptr() as usize,
            0,0x17ff,parent_stat.as_mut_ptr() as usize)
    };
    let target_rc=unsafe {
        sc(N[8],ACTION_AT_FDCWD,path.as_ptr() as usize,
            0x100,0x17ff,target_stat.as_mut_ptr() as usize)
    };
    if parent_rc<0 || target_rc<0 {return false}

    let parent_mount=u64at(&parent_stat,144);
    let target_mount=u64at(&target_stat,144);
    // Refuse to empty a mountpoint itself; nested mounts are also blocked recursively.
    if parent_mount!=0 && target_mount!=0 && parent_mount!=target_mount {
        return false
    }
    action_remove_tree(path,len,0,target_mount)
}

fn action_remove_tree(
    path:&mut [u8;4096],
    len:usize,
    depth:usize,
    parent_mount:u64
)->bool {
    if len<=1 || len>=4095 || depth>40 {return false}

    let mut st=[0u8;256];
    let rc=unsafe {
        sc(N[8],ACTION_AT_FDCWD,path.as_ptr() as usize,
            0x100,0x17ff,st.as_mut_ptr() as usize)
    };
    if rc<0 {return false}

    let mode=u16::from_ne_bytes([st[28],st[29]]);
    let mount=u64at(&st,144);
    if parent_mount!=0 && mount!=0 && parent_mount!=mount {return false}

    // lstat/statx with AT_SYMLINK_NOFOLLOW makes symlinks unlink as links, never traverse them.
    if mode&0xf000 != 0x4000 {
        return action_unlink(&path[..len+1],0)==0
    }

    let fd=open(&path[..len+1],DIR|NOFOLLOW);
    if fd<0 {return false}

    let mut ok=true;
    let mut buf=[0u8;4096];
    loop {
        let n=call(4,fd as usize,buf.as_mut_ptr() as usize,buf.len());
        if n == -4 {continue}
        if n<0 {ok=false;break}
        if n==0 {break}

        let end=n as usize;
        let mut i=0usize;
        while i+19<end {
            let reclen=u16::from_ne_bytes([buf[i+16],buf[i+17]]) as usize;
            if reclen<20 || i+reclen>end {ok=false;break}

            let raw=&buf[i+19..i+reclen];
            let name_len=raw.iter().position(|&c|c==0).unwrap_or(raw.len());
            let name=&raw[..name_len];
            if name!=b"." && name!=b".." {
                let separator=if len>1 {1}else{0};
                let child_len=len+separator+name_len;
                if name_len==0 || child_len>=4095 {ok=false;break}
                if separator==1 {path[len]=b'/'}
                path[len+separator..child_len].copy_from_slice(name);
                path[child_len]=0;
                if !action_remove_tree(path,child_len,depth+1,mount) {
                    ok=false;
                    break
                }
                path[len]=0;
            }
            i+=reclen;
        }
        if !ok {break}
    }

    call(3,fd as usize,0,0);
    if !ok {return false}
    action_unlink(&path[..len+1],0x200)==0
}


struct Tree {
    target:[u8;4096],
    target_len:usize,
    target_index:usize,
     expanded:[u64;128], selected:[u8;4096], marked:[u8;4096], marked_len:usize, status:[u8;128], status_len:usize, plen:usize, typ:u8, count:usize, sel:usize, top:usize, h:usize, mid:usize, hidden:bool, query:[u8;128], qlen:usize, next:usize, first:usize }
fn expand_ancestors(t:&mut Tree,path:&[u8]) {
    for i in 1..=path.len() {
        if i==path.len() || path[i]==b'/' {
            let key=hash(&path[..i]);

            if !t.expanded.contains(&key) {
                if let Some(slot)=t.expanded.iter_mut()
                    .find(|x|**x==0) {
                    *slot=key;
                }
            }
        }
    }
}

fn hash(p:&[u8])->u64{let mut h=14695981039346656037u64;for &b in p{h=(h^b as u64).wrapping_mul(1099511628211)}h.max(1)}
fn row(t:&mut Tree,p:&[u8],len:usize,name:&[u8],depth:usize,typ:u8){let i=t.count;t.count+=1;let marked=t.marked_len==len && len>0 && &t.marked[..len]==&p[..len];

    if t.target_len==len &&
        &t.target[..len]==&p[..len] &&
        t.target_index==usize::MAX {
        t.target_index=i;
    }
 if t.qlen>0 && name.windows(t.qlen).any(|x|x.eq_ignore_ascii_case(&t.query[..t.qlen])){if t.first==usize::MAX{t.first=i}if i>t.sel&&t.next==usize::MAX{t.next=i}}
 if i==t.sel{t.selected[..=len].copy_from_slice(&p[..=len]);t.plen=len;t.typ=typ;}
 if i>=t.top&&i-t.top<t.h-1{pos(i-t.top+1,1);
    out(file_color(name,typ,p));
    if i==t.sel {
        out(b"\x1b[48;2;48;48;48m\x1b[1m");
    }let indent=(depth*2).min(t.mid.saturating_sub(5));for _ in 0..indent{out(b" ")}if typ==4{if depth==0||t.expanded.contains(&hash(&p[..len])){out(b"- ")}else{out(b"+ ")}}else{out(b"  ")}if marked{out(YELLOW);out(b"* ");out(RESET)}else{out(b"  ")}safe(name,t.mid.saturating_sub(indent+5));out(b"\x1b[0m");}}
// TREEFM_ALPHABETICAL_DIRECTORY_ORDER
// Compare names case-insensitively first, then by original bytes for a stable order.
fn treefm_name_cmp(a:&[u8],b:&[u8])->i32 {
    let common=a.len().min(b.len());
    for i in 0..common {
        let x=a[i].to_ascii_lowercase();
        let y=b[i].to_ascii_lowercase();
        if x<y {return -1}
        if x>y {return 1}
    }
    if a.len()<b.len() {return -1}
    if a.len()>b.len() {return 1}
    for i in 0..common {
        if a[i]<b[i] {return -1}
        if a[i]>b[i] {return 1}
    }
    0
}

// Linux getdents does not promise alphabetical order. Re-scan the directory
// and emit the next smallest name each pass: complete sorting without heap
// allocation or a fixed maximum number of entries.
fn walk(t:&mut Tree,p:&mut [u8],len:usize,depth:usize) {
    if depth>24 {return}
    let fd=open(p,DIR|NOFOLLOW);
    if fd<0 {return}

    let mut last=[0u8;256];
    let mut last_len=0usize;

    loop {
        if !seek(fd,0,0) {break}

        let mut best=[0u8;256];
        let mut best_len=0usize;
        let mut best_type=0u8;
        let mut found=false;
        let mut buf=[0u8;512];

        loop {
            let n=call(4,fd as usize,buf.as_mut_ptr() as usize,buf.len());
            if n == -4 {continue}
            if n<=0 {break}

            let end=n as usize;
            let mut i=0usize;
            while i+19<end {
                let reclen=u16::from_ne_bytes([buf[i+16],buf[i+17]]) as usize;
                if reclen<20 || i+reclen>end {break}

                let raw=&buf[i+19..i+reclen];
                let name_len=raw.iter().position(|&x|x==0).unwrap_or(raw.len());
                let name=&raw[..name_len];

                let separator=if len>1 {1}else{0};
                let path_end=len+separator+name_len;
                let eligible=name_len>0
                    && name_len<=255
                    && name!=b"."
                    && name!=b".."
                    && (t.hidden || name.first()!=Some(&b'.'))
                    && path_end+1<p.len()
                    && (last_len==0 || treefm_name_cmp(name,&last[..last_len])>0)
                    && (!found || treefm_name_cmp(name,&best[..best_len])<0);

                if eligible {
                    best[..name_len].copy_from_slice(name);
                    best_len=name_len;
                    best_type=buf[i+18];
                    found=true;
                }
                i+=reclen;
            }
        }

        if !found {break}

        let mut at=len;
        if len>1 {p[at]=b'/';at+=1}
        p[at..at+best_len].copy_from_slice(&best[..best_len]);
        let path_end=at+best_len;
        p[path_end]=0;

        row(t,p,path_end,&best[..best_len],depth,best_type);
        if best_type==4 && t.expanded.contains(&hash(&p[..path_end])) {
            walk(t,p,path_end,depth+1);
        }
        p[len]=0;

        last[..best_len].copy_from_slice(&best[..best_len]);
        last_len=best_len;
    }

    call(3,fd as usize,0,0);
}
#[no_mangle]extern "C" fn run(stack:*const usize)->!{
 let env=unsafe{stack.add(*stack+2)};
 let mut image_active=false;

 let mut root=[0u8;4096];root[0]=b'/';let mut rl=1;unsafe{let mut e=stack.add(*stack+2);while *e!=0{let p=*e as *const u8;if (0..5).all(|i|*p.add(i)==b"HOME="[i])&&*p.add(5)==b'/'{let mut i=0;while i<4095&&*p.add(i+5)!=0{root[i]=*p.add(i+5);i+=1}rl=i;break}e=e.add(1)}}root[rl]=0;
    let mut trash=[0u8;4096];
    let trash_len=trash_path(env,&root[..rl],&mut trash);
    let home=root;
    let home_len=rl;

    root[0]=b'/';
    root[1]=0;
    rl=1;

    let mut home_jump=true;
    let mut parent_jump=false;
    let mut parent=[0u8;4096];
    let mut parent_len=0usize;

    let mut trash_jump=false;
    
 let mut old=[0u8;64];if call(5,0,0x5401,old.as_mut_ptr() as usize)<0{exit()}let mut raw=old;let l=u32at(&raw,12)&!0x0b;raw[12..16].copy_from_slice(&l.to_ne_bytes());raw[22]=0;raw[23]=1;if call(5,0,0x5402,raw.as_ptr() as usize)<0{exit()}
 out(b"\x1b[?1049h\x1b[?25l");let mut t=Tree{
    target:[0;4096],
    target_len:0,
    target_index:usize::MAX,
    expanded:[0;128],selected:[0;4096],marked:[0;4096],marked_len:0,status:[0;128],status_len:0,plen:0,typ:0,count:0,sel:0,top:0,h:0,mid:0,hidden:false,query:[0;128],qlen:0,next:usize::MAX,first:usize::MAX};let mut buf=[0u8;4096];
    let mut searching=false;

    expand_ancestors(&mut t,&home[..home_len]);
 loop{
 if image_active {
     qgsp_clear(env);
     image_active=false;
 }
 let mut ws=[0u16;4];call(5,1,0x5413,ws.as_mut_ptr() as usize);let h=(ws[0] as usize).max(5);let w=(ws[1] as usize).max(20);let mid=w/2;t.h=h;t.mid=mid;t.top=t.sel.saturating_sub(h-2);t.count=0;
    t.target_index=usize::MAX;
    t.target_len=0;

    if home_jump {
        expand_ancestors(&mut t,&home[..home_len]);
        t.target[..home_len].copy_from_slice(&home[..home_len]);
        t.target_len=home_len;
    } else if parent_jump {
        expand_ancestors(&mut t,&parent[..parent_len]);
        t.target[..parent_len].copy_from_slice(&parent[..parent_len]);
        t.target_len=parent_len;
    }

    t.next=usize::MAX;t.first=usize::MAX;t.plen=0;out(b"\x1b[0m\x1b[2J\x1b[H");let mut p=root;row(&mut t,&p,rl,&root[..rl],0,4);walk(&mut t,&mut p,rl,1);

    let trash_index=t.count;

    row(&mut t,&trash,trash_len,b"Trash",0,4);

    if t.expanded.contains(&hash(&trash[..trash_len])) {
        let mut tp=trash;
        walk(&mut t,&mut tp,trash_len,1);
    }

    if home_jump || parent_jump {
        home_jump=false;
        parent_jump=false;

        if t.target_index!=usize::MAX {
            t.sel=t.target_index;
            continue
        }
    }

    if trash_jump {
        trash_jump=false;
        t.sel=trash_index;
        continue
    }
    if t.sel>=t.count{t.sel=t.count.saturating_sub(1);continue}if searching{searching=false;let n=if t.next!=usize::MAX{t.next}else{t.first};if n!=usize::MAX&&n!=t.sel{t.sel=n;continue}}
 out(GRAY);
    for y in 1..h {
        pos(y,mid);
        out(b"\xe2\x94\x82");
    }
    out(RESET);

    let path=&t.selected;let plen=t.plen;let mut typ=t.typ;
 let mut st=[0u8;256];let rc=unsafe{sc(N[8],(-100isize) as usize,path.as_ptr() as usize,0x100,0x7ff,st.as_mut_ptr() as usize)};
 pos(1,mid+2);
    out(file_color(&path[..plen],typ,path));
    out(b"\x1b[1m");
    safe(&path[..plen],w-mid-2);
    out(RESET);if rc==0{pos(2,mid+2);out(GRAY);out(b"Bytes: ");
    out(GREEN);num(u64at(&st,40));out(RESET);pos(3,mid+2);out(GRAY);out(b"UID: ");
    out(CYAN);num(u32at(&st,20) as u64);out(GRAY);out(b" GID: ");
    out(CYAN);num(u32at(&st,24) as u64);out(RESET);pos(4,mid+2);out(GRAY);out(b"Modified: ");
    out(WHITE);num(u64at(&st,112));out(RESET);let mode=u16::from_ne_bytes([st[28],st[29]]);typ=match mode&0xf000{0x4000=>4,0x8000=>8,_=>0};}


 if typ==8 {
     image_active=qgsp_preview(env,&path[..],plen,&ws,mid);
 }
 if typ==8 && !image_active{let f=open(&path[..],0x800|NOFOLLOW);if f>=0{let n=call(0,f as usize,buf.as_mut_ptr() as usize,buf.len());call(3,f as usize,0,0);if n>0{let s=&buf[..n as usize];pos(5,mid+2);if s.contains(&0){out(YELLOW);out(b"Binary file");out(RESET)}else{for (j,line) in s.split(|&x|x==10).take(h.saturating_sub(5)).enumerate(){pos(j+5,mid+2);safe(line,w-mid-2);}}}}}else if typ==4{pos(5,mid+2);out(BLUE);out(b"Directory");out(RESET);}

 if t.status_len>0 {
     pos(h,1);
     out(YELLOW);
     safe(&t.status[..t.status_len],w);
     out(RESET);
 }
 let mut k=0u8;
 if call(0,0,&mut k as *mut u8 as usize,1)<=0{break}
 t.status_len=0;
 match k{
    b'\r'|b'\n'=>{
        if plen<=1 || path[..plen]==trash[..trash_len] {
            action_set_status(&mut t,b"Cannot select root or Trash folder");
        }else if t.marked_len==plen && t.marked[..plen]==path[..plen] {
            t.marked_len=0;
            action_set_status(&mut t,b"Selection cleared");
        }else{
            t.marked[..=plen].copy_from_slice(&path[..=plen]);
            t.marked_len=plen;
            action_set_status(&mut t,b"Selected for action");
        }
    },
    b'd'=>{
        if t.marked_len==0 {
            action_set_status(&mut t,b"Press Enter to select an item first");
        }else if action_is_in_trash(&t.marked,t.marked_len,&trash[..trash_len],trash_len) {
            action_set_status(&mut t,b"Already in Trash; use D to delete permanently");
        }else{
            if image_active {qgsp_clear(env);image_active=false;}
            let selected_len=t.marked_len;
            let mut selected=[0u8;4096];
            selected[..=selected_len].copy_from_slice(&t.marked[..=selected_len]);
            if action_move_to_trash(
                &home[..home_len],home_len,
                &trash[..trash_len+1],trash_len,
                &selected[..=selected_len],selected_len
            ) {
                t.marked_len=0;
                action_set_status(&mut t,b"Moved selected item to Trash");
            }else{
                action_set_status(&mut t,b"Trash move failed (check permissions or filesystem)");
            }
        }
    },
    b'D'=>{
        if t.marked_len==0 {
            action_set_status(&mut t,b"Press Enter to select an item first");
        }else if t.marked_len<=1 || t.marked[..t.marked_len]==trash[..trash_len] {
            action_set_status(&mut t,b"Refusing to delete root or Trash folder");
        }else{
            if image_active {qgsp_clear(env);image_active=false;}
            pos(h,1);
            out(RED);
            out(b"Permanently delete selected item? [y/N] ");
            safe(&t.marked[..t.marked_len],w.saturating_sub(37));
            out(RESET);
            let mut answer=0u8;
            let read=call(0,0,&mut answer as *mut u8 as usize,1);
            if read>0 && (answer==b'y' || answer==b'Y') {
                let selected_len=t.marked_len;
                let mut selected=[0u8;4096];
                selected[..=selected_len].copy_from_slice(&t.marked[..=selected_len]);
                if action_remove_selected(&mut selected,selected_len) {
                    action_remove_trash_info(
                        &trash[..trash_len],trash_len,
                        &selected[..=selected_len],selected_len
                    );
                    t.marked_len=0;
                    action_set_status(&mut t,b"Deleted permanently");
                }else{
                    action_set_status(&mut t,b"Delete failed (permission denied or mounted filesystem)");
                }
            }else{
                action_set_status(&mut t,b"Permanent deletion cancelled");
            }
        }
    },
    b'q'|3=>break,
    b't'=>{
        let key=hash(&trash[..trash_len]);
        if !t.expanded.contains(&key) {
            if let Some(i)=t.expanded.iter().position(|&x|x==0) {
                t.expanded[i]=key;
            }
        }
        trash_jump=true;
    },
    b'~'=>{
        home_jump=true;
    },

    b'\\'=>{
        t.sel=0;
    },

    b'h'=>{
        if plen>1 {
            let n=path[..plen].iter()
                .rposition(|&x|x==b'/')
                .unwrap_or(0).max(1);

            parent[..n].copy_from_slice(&path[..n]);
            parent[n]=0;
            parent_len=n;
            parent_jump=true;
        }
    },
    b'j'=>t.sel=(t.sel+1).min(t.count.saturating_sub(1)),b'k'=>t.sel=t.sel.saturating_sub(1),b'.'=>{t.hidden=!t.hidden;t.sel=0},b' '|b'l' if typ==4&&t.sel!=0=>{let key=hash(&path[..plen]);if let Some(i)=t.expanded.iter().position(|&x|x==key){t.expanded[i]=0}else if let Some(i)=t.expanded.iter().position(|&x|x==0){t.expanded[i]=key}},b'/'=>{t.qlen=0;loop{pos(h,1);out(b"\x1b[2K");out(YELLOW);out(b"/");out(WHITE);safe(&t.query[..t.qlen],w-2);let mut c=0u8;if call(0,0,&mut c as *mut u8 as usize,1)<=0||c==27{t.qlen=0;break}if c==10||c==13{searching=t.qlen>0;break}if c==127||c==8{t.qlen=t.qlen.saturating_sub(1)}else if c>=32&&c<127&&t.qlen<t.query.len(){t.query[t.qlen]=c;t.qlen+=1}}},b'n'=>searching=t.qlen>0,_=>{}}
 }
 if image_active {qgsp_clear(env);}
 call(5,0,0x5402,old.as_ptr() as usize);out(b"\x1b[?25h\x1b[?1049l");exit()
}

