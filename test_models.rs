use *;

#[test]
fn test_mat() {
    let mut memory = debug_platform_initialize_platform_memory();

    let mat = unsafe { Mat::new(&mut memory.numbers_arena, 2, 3).as_mut() };
    mat.set(0, 0, 1.);
    mat.set(0, 1, 2.);
    mat.set(0, 2, 3.);
    mat.set(1, 0, 4.);
    mat.set(1, 1, 5.);
    mat.set(1, 2, 6.);
    assert_eq!(mat.get(0, 0), 1.);
    assert_eq!(mat.get(0, 1), 2.);
    assert_eq!(mat.get(0, 2), 3.);
    assert_eq!(mat.get(1, 0), 4.);
    assert_eq!(mat.get(1, 1), 5.);
    assert_eq!(mat.get(1, 2), 6.);
    assert_eq!(mat.shape(), (2, 3));
}

#[test]
fn test_mean() {
    assert_eq!(mean(&[1., 2., 3., 4., 5., 6.]).unwrap(), 3.5);
    assert_eq!(mean(&[-1., 1.]).unwrap(), 0.);
    assert_eq!(mean(&[7.]).unwrap(), 7.);
    assert_eq!(mean(&[]), None);
}

#[test]
fn test_load_numbers() {
    let mut memory = debug_platform_initialize_platform_memory();

    assert_eq!(
        debug_load_numbers(&mut memory, "./data/numbers_frac\0")
            .unwrap()
            .sum(),
        7.
    );
    assert_eq!(
        debug_load_numbers(&mut memory, "./data/numbers_int\0")
            .unwrap()
            .sum(),
        30.
    );
    assert_eq!(
        debug_load_numbers(&mut memory, "./data/numbers_neg\0")
            .unwrap()
            .sum(),
        -10.
    );
    assert_eq!(
        debug_load_numbers(&mut memory, "./data/numbers_notrail\0")
            .unwrap()
            .sum(),
        18.
    );
    assert!(debug_load_numbers(&mut memory, "./data/numbers_empty\0").is_none());
}

#[test]
fn test_split() {
    let mut memory = debug_platform_initialize_platform_memory();

    assert_eq!(split_sizes(10, 0.6, 0.2).unwrap(), (6, 2, 2));
    assert_eq!(split_sizes(11, 0.6, 0.2).unwrap(), (7, 2, 2));
    assert_eq!(split_sizes(8, 0.6, 0.2).unwrap(), (5, 2, 1));
    assert_eq!(split_sizes(4, 0.6, 0.2).unwrap(), (2, 1, 1));
    assert_eq!(split_sizes(10, 0.36, 0.36).unwrap(), (4, 3, 3));
    assert!(split_sizes(3, 0.6, 0.2).is_none());

    let (t, v, te) = split_sizes(5, 0.6, 0.2).unwrap();
    let n = t + v + te;
    let actual_0 = split(&mut memory, "./data/numbers_random\0", t, v, te).unwrap();
    let actual_1 = split(&mut memory, "./data/numbers_random\0", t, v, te).unwrap();
    assert_eq!(actual_0.indices(), actual_1.indices());
    let indices_0 = actual_0.indices();
    let actual_train = actual_0.train();
    let actual_validation = actual_0.validation();
    let actual_test = actual_0.test();
    assert!(!indices_0
        .iter()
        .enumerate()
        .any(|(i, item)| indices_0[i + 1..].contains(item)));
    assert!(actual_train.iter().all(|&i| i < n));
    assert!(actual_validation.iter().all(|&i| i < n));
    assert!(actual_test.iter().all(|&i| i < n));
    assert!(!actual_train
        .iter()
        .any(|i| actual_validation.contains(i) || actual_test.contains(i)));
    assert!(!actual_validation
        .iter()
        .any(|i| actual_train.contains(i) || actual_test.contains(i)));
    assert!(!actual_test
        .iter()
        .any(|i| actual_train.contains(i) || actual_validation.contains(i)));
    assert!((0..5).all(|x| actual_train
        .iter()
        .chain(actual_validation.iter())
        .chain(actual_test.iter())
        .any(|&y| y == x)));
}
