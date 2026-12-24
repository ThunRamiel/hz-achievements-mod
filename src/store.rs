//! `achievements.tsv`: one line per achievement (seconds since 1970, mod, id, title, description), only ever added to.
use std::collections::HashSet;
use std::io::{Read, Seek, Write};
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum Unlock {
    New,
    Had,
    Invalid,
}

pub struct Store {
    file: std::fs::File,
    have: HashSet<(String, String)>,
}

fn id_ok(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_/.".contains(&b))
}

impl Store {
    pub fn open(path: &Path) -> std::io::Result<Store> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut file = std::fs::OpenOptions::new().create(true).read(true).append(true).open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        // a line cut short by a crash would swallow the next one
        if bytes.last().is_some_and(|b| *b != b'\n') {
            file.write_all(b"\n")?;
        }
        let have = String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                (f.len() == 5).then(|| (f[1].to_owned(), f[2].to_owned()))
            })
            .collect();
        Ok(Store { file, have })
    }

    pub fn unlock(&mut self, source: &str, id: &str, title: &str, description: &str) -> std::io::Result<Unlock> {
        let bad = |s: &str| s.chars().any(char::is_control);
        if !id_ok(source) || !id_ok(id) || title.trim().is_empty() || bad(title) || bad(description) {
            return Ok(Unlock::Invalid);
        }
        let key = (source.to_owned(), id.to_owned());
        if self.have.contains(&key) {
            return Ok(Unlock::Had);
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let before = self.file.metadata()?.len();
        if let Err(e) = self.file.write_all(format!("{now}\t{source}\t{id}\t{title}\t{description}\n").as_bytes()) {
            let _ = self.file.set_len(before).and_then(|()| self.file.seek(std::io::SeekFrom::End(0)));
            return Err(e);
        }
        self.have.insert(key);
        Ok(Unlock::New)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_achievement_is_kept_once_across_restarts_and_a_cut_line_harms_only_itself() {
        let p = std::env::temp_dir().join(format!("hz-ach-{}", std::process::id())).join("achievements.tsv");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        let mut s = Store::open(&p).unwrap();
        assert_eq!(s.unlock("ann/pack", "first", "Zażółć", "").unwrap(), Unlock::New);
        assert_eq!(s.unlock("ann/pack", "first", "Zażółć", "").unwrap(), Unlock::Had);
        for (m, i, t) in [("Ann", "a", "t"), ("ann", "", "t"), ("ann", "a", " "), ("ann", "a", "x\ty"), ("ann", "a", "x\ny")] {
            assert_eq!(s.unlock(m, i, t, "").unwrap(), Unlock::Invalid);
        }
        drop(s);
        std::fs::OpenOptions::new().append(true).open(&p).unwrap().write_all(b"17\tann/pack\tsec").unwrap();
        let mut s = Store::open(&p).unwrap();
        assert_eq!(s.unlock("ann/pack", "first", "t", "").unwrap(), Unlock::Had);
        assert_eq!(s.unlock("ann/pack", "second", "t", "").unwrap(), Unlock::New);
        drop(s);
        assert_eq!(Store::open(&p).unwrap().have.len(), 2);
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
