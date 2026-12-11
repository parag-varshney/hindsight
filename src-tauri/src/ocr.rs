// OCR module - stub implementation (tesseract disabled due to build issues on macOS)

use image::DynamicImage;

/// Initialize Tesseract OCR - stub
pub fn init_tesseract() -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Extract text from image using OCR - stub
pub fn extract_text(_img: &DynamicImage) -> Result<String, Box<dyn std::error::Error>> {
    Ok("OCR not available - tesseract disabled due to build issues. Please install tesseract manually if needed.".to_string())
}

/// Extract text with confidence scores - stub
pub fn extract_text_with_confidence(_img: &DynamicImage) -> Result<Vec<(String, f32)>, Box<dyn std::error::Error>> {
    Ok(vec![])
}

/// Detect question-like regions in text
pub fn detect_question_regions(text: &str) -> Vec<QuestionRegion> {
    let mut regions = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        
        // Check for question patterns
        let is_question = trimmed.ends_with('?')
            || trimmed.to_lowercase().starts_with("what")
            || trimmed.to_lowercase().starts_with("how")
            || trimmed.to_lowercase().starts_with("why")
            || trimmed.to_lowercase().starts_with("which")
            || trimmed.to_lowercase().starts_with("choose")
            || trimmed.to_lowercase().starts_with("select");
            
        // Check for MCQ patterns
        let has_options = trimmed.contains("A)") || trimmed.contains("B)") 
            || trimmed.contains("A.") || trimmed.contains("B.")
            || (i + 1 < lines.len() && (lines[i+1].contains("A)") || lines[i+1].contains("A.")));
        
        // Check for code patterns
        let has_code = trimmed.contains("fn ") || trimmed.contains("function ") 
            || trimmed.contains("def ") || trimmed.contains("class ")
            || trimmed.contains("{") || trimmed.contains("}")
            || trimmed.contains("import ") || trimmed.contains("from ")
            || trimmed.contains("const ") || trimmed.contains("let ");
        
        if is_question || has_options || has_code {
            let start = i.saturating_sub(2);
            let end = (i + 5).min(lines.len());
            let context = lines[start..end].join("\n");
            
            let region_type = if has_options { "mcq" } 
                else if has_code { "dsa" }
                else { "general" };
            
            regions.push(QuestionRegion {
                text: context,
                region_type: region_type.to_string(),
                confidence: if is_question { 0.9 } else if has_options { 0.8 } else { 0.6 },
            });
        }
    }
    
    merge_regions(regions)
}

#[derive(Debug, Clone)]
pub struct QuestionRegion {
    pub text: String,
    pub region_type: String,
    pub confidence: f32,
}

fn merge_regions(regions: Vec<QuestionRegion>) -> Vec<QuestionRegion> {
    if regions.is_empty() {
        return regions;
    }
    
    let mut merged = Vec::new();
    let mut current = regions[0].clone();
    
    for region in regions.into_iter().skip(1) {
        if region.region_type == current.region_type {
            current.text = format!("{}\n\n---SPLIT---\n\n{}", current.text, region.text);
            current.confidence = current.confidence.max(region.confidence);
        } else {
            merged.push(current);
            current = region;
        }
    }
    merged.push(current);
    
    merged
}

/// Classify question type from text
pub fn classify_question_type(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    
    if lower.contains("choose") || lower.contains("select") || lower.contains("which of the following")
        || lower.contains("a)") || lower.contains("b)") || lower.contains("c)") || lower.contains("d)")
        || lower.contains("option a") || lower.contains("option b") {
        return "mcq";
    }
    
    if lower.contains("algorithm") || lower.contains("complexity") || lower.contains("time complexity")
        || lower.contains("space complexity") || lower.contains("leetcode") || lower.contains("hackerrank")
        || lower.contains("function") || lower.contains("implement") || lower.contains("return")
        || lower.contains("array") || lower.contains("tree") || lower.contains("graph")
        || lower.contains("dynamic programming") || lower.contains("recursion") {
        return "dsa";
    }
    
    if lower.contains("tell me about") || lower.contains("describe a time") || lower.contains("example of")
        || lower.contains("challenge") || lower.contains("conflict") || lower.contains("leadership")
        || lower.contains("team") || lower.contains("mistake") || lower.contains("failure")
        || lower.contains("strength") || lower.contains("weakness") || lower.contains("why do you want") {
        return "behavioral";
    }
    
    "general"
}