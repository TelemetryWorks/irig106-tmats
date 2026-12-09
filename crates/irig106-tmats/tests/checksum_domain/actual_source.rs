fn main() {
    let chunks:[&[u8];5]=[b"\r\nA:",b"\0\x80;G\\S",b"",b"HA:0;",b"Z:\xff;"];
    let charge=Workspace::<Raw<'_>>::charge();
    let mut b=ManagedBudget::new(charge-1);
    let (refused,counts)=allocator::measured(||Workspace::<Raw<'_>>::admit_with(&mut b,||panic!("too early")));
    allocator::zero(counts);assert!(matches!(refused,Err(Admission::Budget(_))));assert_eq!(b.charged(),0);
    b.try_set_limit(charge).unwrap();
    let (mut w,counts)=allocator::measured(||Workspace::admit_with(&mut b,||Raw::new(&chunks)).unwrap());
    allocator::zero(counts);assert_eq!(b.charged(),charge);
    let ((),counts)=allocator::measured(||{
        for _ in 0..1024 {
            let mut work=Work::default();
            // Literal raw offsets, original case/control/high bytes and no copy.
            let recipe=w.recipe(Carrier::RawText,Some(Span::new(7,8,19).unwrap())).unwrap();
            let mut p=recipe.parts(&mut work).unwrap();
            assert_eq!(p.next(),Some((0,&b"\r\nA:"[..])));
            assert_eq!(p.next(),Some((4,&b"\0\x80;"[..])));
            assert_eq!(p.next(),Some((15,&b"Z:\xff;"[..])));
            assert!(p.next().is_none());assert!(p.next().is_none());
            assert_eq!(work.bytes,19);assert_eq!(work.chunks,5);assert_eq!(work.transitions,4);
            assert_eq!(w.recipe(Carrier::Format4,None).err(),Some(Refusal::WrongDomain));
        }
    });
    allocator::zero(counts);assert_eq!(b.charged(),charge);
    // Allocator sensitivity controls: all three entry points independently fire.
    let (_,c)=allocator::measured(||std::hint::black_box(Box::new([1u8;128])));assert!(c.alloc>0);
    let (_,c)=allocator::measured(||std::hint::black_box(vec![0u8;128]));assert!(c.zeroed>0);
    let mut v=Vec::<u8>::with_capacity(1);
    let (_,c)=allocator::measured(||v.reserve(1024));assert!(c.realloc>0);
    assert!(std::panic::catch_unwind(||allocator::zero(c)).is_err());
}
