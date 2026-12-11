use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ChatMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

/// OpenAI client for GPT-4o
pub struct OpenAIClient {
    client: Client,
    api_key: String,
    model: String,
}

impl OpenAIClient {
    pub fn new(api_key: String, model: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to create HTTP client");

        Self { client, api_key, model }
    }

    /// Send a chat completion request
    pub async fn chat_completion(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let request = OpenAIRequest {
            model: self.model.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: system_prompt.to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: user_prompt.to_string(),
                },
            ],
            temperature: Some(0.3),
            max_tokens: Some(4000),
            stream: Some(false),
        };

        let response = self
            .client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("OpenAI API error: {}", error_text).into());
        }

        let openai_response: OpenAIResponse = response.json().await?;

        openai_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| "No response from OpenAI".into())
    }

    /// Stream chat completion (for future use)
    pub async fn chat_completion_stream(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // TODO: Implement streaming for real-time responses
        Ok(())
    }
}

/// Analyze captured screen content with AI
pub async fn analyze_with_ai(
    api_key: &str,
    model: &str,
    mode: &str,
    question_text: &str,
    custom_prompt: Option<&str>,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = OpenAIClient::new(api_key.to_string(), model.to_string());

    let system_prompt = match mode {
        "mcq" => custom_prompt.unwrap_or(DEFAULT_MCQ_PROMPT),
        "dsa" => custom_prompt.unwrap_or(DEFAULT_DSA_PROMPT),
        "behavioral" => custom_prompt.unwrap_or(DEFAULT_BEHAVIORAL_PROMPT),
        _ => custom_prompt.unwrap_or(DEFAULT_GENERAL_PROMPT),
    };

    client.chat_completion(system_prompt, question_text).await
}

// Default prompt templates
const DEFAULT_MCQ_PROMPT: &str = r#"You are an expert at analyzing multiple choice questions. Given the text extracted from a screen capture, identify:
1. The complete question being asked
2. All answer options (A, B, C, D, etc.)
3. The correct answer with clear explanation
4. Why each incorrect option is wrong

Format your response as:
**Question:** [question text]
**Options:** A) [option A] B) [option B] C) [option C] D) [option D]
**Correct Answer:** [letter] - [explanation]
**Why others are wrong:** [brief explanation for each incorrect option]"#;

const DEFAULT_DSA_PROMPT: &str = r#"You are a senior software engineer helping with coding interview problems. Given the problem text from a screen capture, provide:
1. Problem understanding (2-3 sentences)
2. Optimal approach/algorithm with intuition
3. Time and space complexity
4. Clean, well-commented code in the most appropriate language (detect from context)
5. Key edge cases handled
6. Alternative approaches if relevant

Format as a structured interview response with clear sections."#;

const DEFAULT_BEHAVIORAL_PROMPT: &str = r#"You are an interview coach. Given a behavioral interview question from a screen capture, provide a structured answer using the STAR format:
- **Situation:** Context and background
- **Task:** Your specific responsibility
- **Action:** Concrete steps you took (be specific)
- **Result:** Quantified outcome with metrics

Also include:
- Key talking points to emphasize
- Variations for different experience levels (junior/mid/senior)
- Common follow-up questions to prepare for"#;

const DEFAULT_GENERAL_PROMPT: &str = r#"Analyze the text from a screen capture and provide a helpful, structured response based on the content."#;