use crate::constants;

use chrono::NaiveDate;
use rsraw::RawImage;
use std::collections::HashMap;
use std::fs::{self, File, exists};
use std::io::{self, Error, ErrorKind, Read};
use std::path::PathBuf;

fn build_dop_path(img_path: &PathBuf) -> PathBuf {
    let mut dop_path = img_path.clone();
    dop_path.add_extension(constants::DOP_EXTENSION);
    dop_path
}

fn list(directory: &PathBuf) -> io::Result<Vec<PathBuf>> {
    if directory.to_str().is_none() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("`directory` have empty value."),
        ));
    }
    if !directory.is_dir() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("`{}` is not a directory.", directory.display()),
        ));
    }

    println!("Reading directory `{0}`...", directory.to_str().unwrap());
    let read_dir_result = fs::read_dir(directory)?;
    let mut result: Vec<PathBuf> = Vec::with_capacity(read_dir_result.size_hint().0); // .0 is an estimated minimal list size.
    for entry in read_dir_result {
        if entry.is_err() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("Error reading of an entry from `{0}`.", directory.display()),
            ));
        }
        let entry = entry?;

        if !entry.file_type()?.is_file() {
            continue;
        }

        let file_path = entry.path();
        let extension = file_path.extension();
        if extension.is_none() {
            continue;
        }
        let extension = extension.unwrap();

        if constants::RAW_FILES.contains(&extension.to_string_lossy().to_lowercase().as_ref()) {
            result.push(file_path);
        }
    }

    result.sort();
    Ok(result)
}

// Gets naive date when the RAW was shot.
// Its intentionally naive, i.e. a date in timezone which was set in the camera.
fn get_shot_date(path: &PathBuf) -> io::Result<NaiveDate> {
    // Unfortunately I haven't found a library that can extract EXIF from file without
    // reading the whole file into memory.
    let mut file = File::open(path)?;
    let mut buf: Vec<u8> = Vec::with_capacity(file.metadata()?.len() as usize);
    file.read_to_end(&mut buf)?;

    let raw_image = RawImage::open(&buf);
    if raw_image.is_err() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("Error reading RAW file `{0}`.", path.display()),
        ));
    }
    let raw_image = raw_image.unwrap();

    let datetime = raw_image.datetime();
    if datetime.is_none() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("EXIF does not contain shot date. `{0}`.", path.display()),
        ));
    }

    Ok(datetime.unwrap().date_naive())
}

#[derive(Debug)]
struct PicDescriptor {
    path: PathBuf,
    target: PathBuf,
    has_dop: bool,
}
impl PicDescriptor {
    fn to_move_description(&self) -> String {
        let mut from_path = self.path.file_name().unwrap().display().to_string();
        if self.has_dop {
            from_path.push_str(" (+dop)");
        }

        format!("{} -> {}", from_path, self.target.display())
    }
}

fn build_target_path(from: &PathBuf, to: &PathBuf, date: NaiveDate) -> io::Result<PathBuf> {
    let filename = from.file_name();
    if filename.is_none() {
        return Err(Error::new(
            ErrorKind::InvalidFilename,
            format!("Cannot extract filename from `{0}`.", from.display()),
        ));
    };

    let mut result = to.clone();
    result.push(PathBuf::from(date.format("%Y-%m-%d").to_string()));
    result.push(filename.unwrap());

    Ok(result)
}

// It will just skip a file on any raw picture reading error.
fn map(files: &Vec<PathBuf>, to: &PathBuf) -> HashMap<NaiveDate, Vec<PicDescriptor>> {
    let mut result = HashMap::new();
    for path in files {
        let shot_date = get_shot_date(path);
        if shot_date.is_err() {
            eprintln!(
                "Cannot extract shot date from `{}`. Skipping.",
                path.display()
            );
            continue;
        }
        let shot_date = shot_date.unwrap();

        let has_dop = exists(&build_dop_path(&path));
        if has_dop.is_err() {
            eprintln!(
                "I/O error when trying to look for DOP file for {}.",
                path.display()
            );
            continue;
        }
        let has_dop = has_dop.unwrap();

        if !result.contains_key(&shot_date) {
            result.insert(shot_date.clone(), vec![]);
        }

        let target_path = build_target_path(&path, &to, shot_date);
        if target_path.is_err() {
            eprintln!("Error building target path for {}.", path.display());
            continue;
        }
        let to_path = target_path.unwrap();

        result.get_mut(&shot_date).unwrap().push(PicDescriptor {
            path: path.clone(),
            target: to_path,
            has_dop: has_dop,
        });
    }
    result
}

fn apply_move(map: HashMap<NaiveDate, Vec<PicDescriptor>>) -> io::Result<()> {
    for (_, descriptors) in map.iter() {
        for descriptor in descriptors {
            let mut to_directory = descriptor.target.clone();

            if !to_directory.pop() {
                return Err(Error::new(
                    ErrorKind::InvalidFilename,
                    format!(
                        "Cannot extract directory from `{0}`.",
                        to_directory.display()
                    ),
                ));
            }
            if !std::fs::exists(&to_directory)? {
                std::fs::create_dir_all(to_directory)?;
            }

            println!("{}", descriptor.to_move_description());
            std::fs::rename(&descriptor.path, &descriptor.target)?;
            if descriptor.has_dop {
                std::fs::rename(
                    build_dop_path(&descriptor.path),
                    build_dop_path(&descriptor.target),
                )?;
            }
        }
    }
    Ok(())
}

pub fn move_command(from: &PathBuf, to: &PathBuf, apply: bool, verbose: bool) -> io::Result<()> {
    let all_pictures = list(from)?;
    eprintln!("Found {} pictures.", all_pictures.len());
    if verbose {
        eprintln!("{:#?}", all_pictures);
    }
    let files_map = map(&all_pictures, to);
    if apply {
        apply_move(files_map)?;
    } else {
        for (_, descriptors) in files_map.iter() {
            for descriptor in descriptors {
                println!("{}", descriptor.to_move_description());
            }
        }
    }
    Ok(())
}
