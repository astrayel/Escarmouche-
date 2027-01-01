//! Bassins fermés de l'éditeur. Les hauteurs et les niveaux sont en centimètres.
use crate::fx::M;
use crate::map::{g, MapData, WATER};

impl MapData {
    pub fn water_at(&self, x: i32, y: i32) -> i32 {
        if self.lakes.is_empty() || x < 0 || y < 0 || x >= self.w * M || y >= self.h * M {
            return WATER;
        }
        let cell = (y / M * self.w + x / M) as u32;
        self.lakes.get(&cell).map_or(WATER, |&(level, _)| level as i32)
    }

    // Explore le relief sous le niveau proposé. Un chemin vers le bord vide la cuvette.
    fn basin(&self, start: usize, level: i32) -> Option<Vec<usize>> {
        let stride = self.w as usize + 1;
        let mut seen = vec![false; self.height.len()];
        let mut stack = vec![start];
        let mut inside = Vec::new();
        seen[start] = true;
        while let Some(i) = stack.pop() {
            if i < stride || i >= self.height.len() - stride || i % stride == 0 || i % stride == stride - 1 {
                return None;
            }
            inside.push(i);
            for j in [i - 1, i + 1, i - stride, i + stride] {
                if !seen[j] && (self.height[j] as i32) < level {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        Some(inside)
    }

    pub fn fill_basin(&mut self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return false; }
        let stride = self.w as usize + 1;
        let i = y as usize * stride + x as usize;
        let start = [i, i + 1, i + stride, i + stride + 1].into_iter()
            .min_by_key(|&j| self.height[j]).unwrap();
        let mut low = WATER.max(self.height[start] as i32);
        let mut high = self.height.iter().copied().max().unwrap() as i32 + 1;
        // Dernière cote avant débordement. Ne jamais creuser ni aplanir le fond.
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if self.basin(start, mid).is_some() { low = mid; } else { high = mid; }
        }
        if low <= WATER || low <= self.height[start] as i32 { return false; }
        let Some(vertices) = self.basin(start, low) else { return false };
        for vertex in vertices {
            // Les quatre cases incluent le rivage, découpé par le shader du terrain.
            for corner in [vertex, vertex - 1, vertex - stride, vertex - stride - 1] {
                let cell = corner - corner / stride;
                let entry = self.lakes.entry(cell as u32).or_insert((low as i16, self.ground[cell]));
                entry.0 = low as i16;
                let bed = [corner, corner + 1, corner + stride, corner + stride + 1]
                    .iter().map(|&j| self.height[j] as i32).sum::<i32>() / 4;
                self.ground[cell] = if bed < low - 70 { g::DEEP } else if bed < low { g::FORD } else { entry.1 };
            }
        }
        true
    }

    /// Après un coup de pinceau, retrouver le fond de chaque bassin et sa nouvelle rive.
    pub fn reflood(&mut self) {
        let mut seeds = Vec::new();
        while let Some((&cell, _)) = self.lakes.first_key_value() {
            seeds.push(self.remove_lake(cell));
        }
        for cell in seeds {
            if !self.lakes.contains_key(&cell) {
                self.fill_basin(cell as i32 % self.w, cell as i32 / self.w);
            }
        }
    }

    pub fn drain_basin(&mut self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return false; }
        let start = (y * self.w + x) as u32;
        if !self.lakes.contains_key(&start) { return false; }
        self.remove_lake(start);
        true
    }

    fn remove_lake(&mut self, start: u32) -> u32 {
        let level = self.lakes[&start].0;
        let mut bottom = start;
        let mut stack = vec![start];
        let w = self.w as u32;
        while let Some(i) = stack.pop() {
            if !self.lakes.get(&i).is_some_and(|v| v.0 == level) { continue; }
            if self.hv((i % w) as i32, (i / w) as i32) < self.hv((bottom % w) as i32, (bottom / w) as i32) {
                bottom = i;
            }
            self.ground[i as usize] = self.lakes.remove(&i).unwrap().1;
            if i % w > 0 { stack.push(i - 1); }
            if i % w + 1 < w { stack.push(i + 1); }
            if i >= w { stack.push(i - w); }
            stack.push(i + w);
        }
        bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_ponds_save_and_drain() {
        let mut m = MapData::blank("Étangs", 64, 64);
        m.height.fill(500);
        for (x, rim) in [(12, 3400), (40, 1000)] {
            for j in 8..=16 { for i in x-4..=x+4 {
                m.height[j*65+i] = if j==8 || j==16 || i==x-4 || i==x+4 { rim } else { rim-200 };
            }}
            m.height[8*65+x] = rim-30;
        }
        let original = m.clone();
        assert!(!m.fill_basin(0,0));
        assert!(m.fill_basin(12,12) && m.fill_basin(40,12));
        let mut m = MapData::from_bytes(&m.to_bytes()).unwrap();
        assert_eq!(m.height, original.height);
        assert_eq!(m.water_at(12*M,12*M),3370);
        assert_eq!(m.water_at(40*M,12*M),970);
        assert_eq!(m.ground[12*64+12],g::DEEP);
        m.height[8*65+12] = 3300;
        m.reflood();
        assert_eq!(m.water_at(12*M,12*M),3300);
        m.height[8*65+12] = 3370;
        assert!(m.drain_basin(12,12));
        assert_eq!(m.water_at(40*M,12*M),970);
        assert!(m.drain_basin(40,12));
        assert_eq!(m.to_bytes(),original.to_bytes());
    }
}
