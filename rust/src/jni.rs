//! JNI bridge: fungsi dipanggil dari Kotlin (MainActivity).

use crate::{avatar, wallpapers, Canvas};
use jni::objects::{JClass, JIntArray};
use jni::sys::{jint, jlong};
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_example_avatarstudio_MainActivity_renderImage<
    'local,
>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    kind: jint,
    subtype: jint,
    seed: jlong,
    gender: jint,
    hair_color: jint,
    width: jint,
    height: jint,
) -> JIntArray<'local> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if kind == 0 {
            avatar::render(w, h, seed as u64, gender as i64, hair_color as i64)
        } else {
            wallpapers::render(w, h, seed as u64, subtype as i64)
        }
    }));

    let canvas: Canvas = result.unwrap_or_else(|_| Canvas::new(1, 1));
    let data: Vec<jint> = canvas.px.iter().map(|&p| p as jint).collect();

    let arr = env
        .new_int_array(data.len() as i32)
        .unwrap_or_else(|_| env.new_int_array(0).expect("jni"));
    if env.set_int_array_region(&arr, 0, &data).is_err() {
        // array tetap dikembalikan; Kotlin memvalidasi panjangnya
    }
    arr
}
