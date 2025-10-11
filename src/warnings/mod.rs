//! Warning system for unsupported features

pub mod detection;

use std::fmt;

pub use detection::{detect_yaml_unsupported_features, detect_xml_unsupported_features};

/// Represents a warning about an unsupported feature
#[derive(Debug, Clone)]
pub struct Warning {
    pub line: Option<usize>,
    pub element: String,
    pub feature: String,
    pub reason: String,
}

impl Warning {
    pub fn new(feature: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            line: None,
            element: String::new(),
            feature: feature.into(),
            reason: reason.into(),
        }
    }
    
    pub fn with_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
    
    pub fn with_element(mut self, element: impl Into<String>) -> Self {
        self.element = element.into();
        self
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Warning")?;
        
        if let Some(line) = self.line {
            write!(f, " (line {})", line)?;
        }
        
        if !self.element.is_empty() {
            write!(f, " [{}]", self.element)?;
        }
        
        write!(f, ": {}", self.feature)?;
        
        if !self.reason.is_empty() {
            write!(f, " - {}", self.reason)?;
        }
        
        Ok(())
    }
}

/// Collects warnings during conversion
#[derive(Debug, Default, Clone)]
pub struct WarningCollector {
    pub warnings: Vec<Warning>,
}

impl WarningCollector {
    pub fn new() -> Self {
        Self {
            warnings: Vec::new(),
        }
    }
    
    pub fn add(&mut self, warning: Warning) {
        self.warnings.push(warning);
    }
    
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
    
    pub fn count(&self) -> usize {
        self.warnings.len()
    }
    
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }
    
    /// Print all warnings to stderr
    pub fn print_warnings(&self) {
        for warning in &self.warnings {
            eprintln!("{}", warning);
        }
        
        if self.has_warnings() {
            eprintln!("\n{} warning(s) generated. Unsupported features have been ignored.", self.count());
        }
    }
    
    /// Clear all warnings
    pub fn clear(&mut self) {
        self.warnings.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_warning_display() {
        let warning = Warning::new("YAML anchors", "JSON does not support anchors")
            .with_line(42)
            .with_element("defaults");
        
        let display = format!("{}", warning);
        assert!(display.contains("Warning"));
        assert!(display.contains("line 42"));
        assert!(display.contains("[defaults]"));
        assert!(display.contains("YAML anchors"));
        assert!(display.contains("JSON does not support anchors"));
    }
    
    #[test]
    fn test_warning_collector() {
        let mut collector = WarningCollector::new();
        
        assert!(!collector.has_warnings());
        assert_eq!(collector.count(), 0);
        
        collector.add(Warning::new("Feature 1", "Reason 1"));
        collector.add(Warning::new("Feature 2", "Reason 2"));
        
        assert!(collector.has_warnings());
        assert_eq!(collector.count(), 2);
        
        collector.clear();
        assert!(!collector.has_warnings());
    }
}

