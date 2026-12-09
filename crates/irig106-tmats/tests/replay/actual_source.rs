#[derive(Debug)]
struct Sentinel(u64);
impl std::fmt::Display for Sentinel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sentinel {}", self.0)
    }
}
impl std::error::Error for Sentinel {}
struct Sink {
    out: [u8; 128],
    len: usize,
    cap: usize,
    calls: usize,
    flush: usize,
    stop: Option<usize>,
    error: Option<io::Error>,
    oversized: bool,
    oversize_after: usize,
    panic: bool,
}
impl Sink {
    fn new(cap: usize) -> Self {
        Self {
            out: [0; 128],
            len: 0,
            cap,
            calls: 0,
            flush: 0,
            stop: None,
            error: None,
            oversized: false,
            oversize_after: 0,
            panic: false,
        }
    }
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        assert!(self.calls <= 128, "unbounded sink retry");
        assert!(!b.is_empty(), "empty pair offered to sink");
        if self.oversized && self.calls > self.oversize_after {
            return Ok(b.len() + 1);
        }
        if self.stop == Some(self.len) {
            if self.panic {
                panic!("sink");
            }
            return Err(self.error.take().expect("one failure only"));
        }
        let n = b
            .len()
            .min(self.cap)
            .min(self.stop.map_or(usize::MAX, |p| p - self.len));
        self.out[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flush += 1;
        Err(ErrorKind::Unsupported.into())
    }
}
fn main() {
    let chunks: [&[u8]; 5] = [b"\r\nA:\0", b"", b"\xff;G\\SHA:0;", b"tail", b""];
    let expected = b"\r\nA:\0\xff;G\\SHA:0;tail";
    let source = Raw::new(&chunks).unwrap();
    let charge = Workspace::charge::<Raw<'_>>();
    let mut b = ManagedBudget::new(charge - 1);
    let (refused, c) = allocator::measured(|| Workspace::admit::<Raw<'_>>(&mut b));
    allocator::zero(c);
    assert!(matches!(refused, Err(Admission::Budget(_))));
    assert_eq!(b.charged(), 0);
    b.try_set_limit(charge).unwrap();
    let (mut workspace, c) = allocator::measured(|| Workspace::admit::<Raw<'_>>(&mut b).unwrap());
    allocator::zero(c);
    assert_eq!(b.charged(), charge);
    for cap in [1usize, 2, 7, usize::MAX] {
        let mut sink = Sink::new(cap);
        let mut work = Work::default();
        let (result, c) =
            allocator::measured(|| emit(&source, &mut sink, &mut workspace, &mut work));
        allocator::zero(c);
        result.unwrap();
        assert_eq!(&sink.out[..sink.len], expected);
        assert_eq!(sink.flush, 0);
        assert!(sink.calls <= expected.len());
        assert_eq!(work.accepted, expected.len());
    }
    for at in 0..=expected.len() {
        for kind in [
            ErrorKind::Interrupted,
            ErrorKind::WouldBlock,
            ErrorKind::BrokenPipe,
        ] {
            let mut sink = Sink::new(3);
            sink.stop = Some(at);
            sink.error = Some(kind.into());
            let (result, c) = allocator::measured(|| {
                emit(&source, &mut sink, &mut workspace, &mut Work::default())
            });
            allocator::zero(c);
            if at == expected.len() {
                result.unwrap();
            } else {
                assert_eq!(result.unwrap_err().kind(), kind);
            }
            assert_eq!(&sink.out[..sink.len], &expected[..at]);
            assert_eq!(sink.flush, 0);
            assert!(sink.calls <= expected.len() + 1);
        }
    }
    // Accept A first, then illegally acknowledge four bytes from BCD. Four
    // fits the ORIGINAL chunk, so the guard must use the REMAINING slice.
    let late_chunks: [&[u8]; 1] = [b"ABCD"];
    let late_source = Raw::new(&late_chunks).unwrap();
    let mut late = Sink::new(1);
    late.oversized = true;
    late.oversize_after = 1;
    let mut work = Work::default();
    let (result, counts) =
        allocator::measured(|| emit(&late_source, &mut late, &mut workspace, &mut work));
    allocator::zero(counts);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
    assert_eq!(late.calls, 2);
    assert_eq!(&late.out[..late.len], b"A");
    assert_eq!(work.accepted, 1);
    assert_eq!(b.charged(), charge);
    let mut custom = Sink::new(1);
    custom.stop = Some(1);
    custom.error = Some(io::Error::new(ErrorKind::Other, Sentinel(0x1234)));
    let pointer = std::ptr::from_ref(
        custom
            .error
            .as_ref()
            .unwrap()
            .get_ref()
            .unwrap()
            .downcast_ref::<Sentinel>()
            .unwrap(),
    );
    let (result, c) =
        allocator::measured(|| emit(&source, &mut custom, &mut workspace, &mut Work::default()));
    allocator::zero(c);
    let e = result.unwrap_err();
    assert_eq!(
        std::ptr::from_ref(e.get_ref().unwrap().downcast_ref::<Sentinel>().unwrap()),
        pointer
    );
    assert_eq!(
        e.get_ref().unwrap().downcast_ref::<Sentinel>().unwrap().0,
        0x1234
    );
    let mut os = Sink::new(2);
    os.stop = Some(0);
    os.error = Some(io::Error::from_raw_os_error(5));
    let (result, c) =
        allocator::measured(|| emit(&source, &mut os, &mut workspace, &mut Work::default()));
    allocator::zero(c);
    assert_eq!(result.unwrap_err().raw_os_error(), Some(5));
    let mut zero = Sink::new(0);
    let (result, c) =
        allocator::measured(|| emit(&source, &mut zero, &mut workspace, &mut Work::default()));
    allocator::zero(c);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::WriteZero);
    assert_eq!(zero.calls, 1);
    let mut oversized = Sink::new(1);
    oversized.oversized = true;
    let (result, c) = allocator::measured(|| {
        emit(
            &source,
            &mut oversized,
            &mut workspace,
            &mut Work::default(),
        )
    });
    allocator::zero(c);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
    assert_eq!(oversized.calls, 1);
    let empty: [&[u8]; 3] = [b"", b"", b""];
    let empty = Raw::new(&empty).unwrap();
    let mut sink = Sink::new(0);
    let (result, c) =
        allocator::measured(|| emit(&empty, &mut sink, &mut workspace, &mut Work::default()));
    allocator::zero(c);
    result.unwrap();
    assert_eq!(sink.calls, 0);
    assert_eq!(b.charged(), charge);
    // Independently live allocation counters; a realloc-only regression is caught.
    let (_, c) = allocator::measured(|| std::hint::black_box(Box::new([1u8; 64])));
    assert!(c.alloc > 0);
    let (_, c) = allocator::measured(|| std::hint::black_box(vec![0u8; 64]));
    assert!(c.zeroed > 0);
    let mut v = Vec::<u8>::with_capacity(1);
    let (_, c) = allocator::measured(|| v.reserve(512));
    assert!(c.realloc > 0);
    assert!(std::panic::catch_unwind(|| allocator::zero(c)).is_err());
}
