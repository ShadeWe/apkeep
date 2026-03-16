use std::cmp::max;
use std::process;
use std::rc::Rc;

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use crate::consts;

pub fn progress_wrapper_with_size_check(mp: Rc<MultiProgress>, maxsize: f64) -> Box<dyn Fn(String, u64) -> Box<dyn Fn(u64) -> ()>> {
    Box::new(move |filename, length| {

        let length_in_mib = length as f64 / 1_048_576.0;
        if maxsize > 0.0 && length_in_mib > maxsize {
            println!("Maximum file size limit exceeded. Exit program, skipping download ...");
            process::exit(0);
        }

        let mp1 = Rc::clone(&mp);
        let mp2 = Rc::clone(&mp);
        let pb = ProgressBar::new(length).with_message(filename);
        pb.set_style(ProgressStyle::with_template(
            consts::PROGRESS_STYLE).unwrap());
        let pb = mp1.add(pb);
        Box::new(move |downloaded| {
            if !pb.is_finished() {
                pb.set_position(downloaded);
                if length == downloaded {
                    pb.finish();
                    mp2.remove(&pb);
                }
            }
        })
    })
}

pub fn progress_wrapper(mp: Rc<MultiProgress>) -> Box<dyn Fn(String, u64) -> Box<dyn Fn(u64) -> ()>> {
    Box::new(move |filename, length| {
        let mp1 = Rc::clone(&mp);
        let mp2 = Rc::clone(&mp);
        let pb = ProgressBar::new(length).with_message(filename);
        pb.set_style(ProgressStyle::with_template(
                consts::PROGRESS_STYLE).unwrap());
        let pb = mp1.add(pb);
        Box::new(move |downloaded| {
            if !pb.is_finished() {
                pb.set_position(downloaded);
                if length == downloaded {
                    pb.finish();
                    mp2.remove(&pb);
                }
            }
        })
    })
}
