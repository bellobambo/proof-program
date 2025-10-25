use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("BTNhwSMosCzNXhNqvrEDmjMMcjQENWRKXULBWpVrpkHt");

#[program]
pub mod proofsol {
    use super::*;

    pub fn register_user(ctx: Context<RegisterUser>, name: String, role: UserRole) -> Result<()> {
        if name.is_empty() {
            return err!(ErrorCode::EmptyUserName);
        }

        let user = &mut ctx.accounts.user;
        user.authority = *ctx.accounts.authority.key;
        user.name = name.clone();
        user.role = role;
        msg!("User '{}' registered successfully as {:?}", name, role);
        Ok(())
    }

    pub fn create_course(ctx: Context<CreateCourse>, title: String) -> Result<()> {
        if title.is_empty() {
            return err!(ErrorCode::EmptyCourseTitle);
        }

        let course = &mut ctx.accounts.course;
        course.title = title;
        course.lecturer = *ctx.accounts.lecturer.key;

        // --- Fixed Reward Logic (0.005 SOL) ---
        const BONUS_LAMPORTS: u64 = 5_000_000; // 0.005 SOL (1 SOL = 1_000_000_000 lamports)

        let lecturer = &ctx.accounts.lecturer;
        let owner = &ctx.accounts.owner;
        let system_program = &ctx.accounts.system_program;

        let cpi_accounts = Transfer {
            from: lecturer.to_account_info(),
            to: owner.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(system_program.to_account_info(), cpi_accounts);
        transfer(cpi_ctx, BONUS_LAMPORTS)?;

        msg!(
            "✅ 0.005 SOL ({} lamports) sent to owner wallet {:?}",
            BONUS_LAMPORTS,
            owner.key()
        );
        msg!("Course created successfully by lecturer {:?}", lecturer.key());

        Ok(())
    }

    pub fn create_exam(
        ctx: Context<CreateExam>,
        title: String,
        date: i64,
        duration: i64,
    ) -> Result<()> {
        if title.is_empty() || duration <= 0 {
            return err!(ErrorCode::InvalidExamDetails);
        }
        let exam = &mut ctx.accounts.exam;
        exam.title = title;
        exam.course = ctx.accounts.course.key();
        exam.date = date;
        exam.duration = duration;
        msg!("Exam created successfully");
        Ok(())
    }

    pub fn upload_questions(
        ctx: Context<UploadQuestions>,
        questions: Vec<String>,
        answers: Vec<String>,
    ) -> Result<()> {
        if questions.len() != answers.len() || questions.is_empty() {
            return err!(ErrorCode::InvalidQuestionFormat);
        }

        let qa = &mut ctx.accounts.qa;
        qa.exam = ctx.accounts.exam.key();
        qa.questions = questions;
        qa.answers = answers;
        msg!("Questions uploaded successfully");
        Ok(())
    }

    pub fn enroll_course(ctx: Context<EnrollCourse>) -> Result<()> {
        let enrollment = &mut ctx.accounts.enrollment;
        enrollment.student = *ctx.accounts.student.key;
        enrollment.course = ctx.accounts.course.key();
        msg!("Student enrolled successfully");
        Ok(())
    }

    pub fn submit_exam(ctx: Context<SubmitExam>, student_answers: Vec<String>) -> Result<()> {
        let qa = &ctx.accounts.qa;
        if student_answers.len() != qa.answers.len() {
            return err!(ErrorCode::AnswerCountMismatch);
        }

        let mut score = 0;
        for (i, answer) in student_answers.iter().enumerate() {
            if answer == &qa.answers[i] {
                score += 1;
            }
        }

        let percentage = (score * 100) / qa.answers.len();
        let result = &mut ctx.accounts.result;
        result.student = *ctx.accounts.student.key;
        result.exam = ctx.accounts.exam.key();
        result.score = percentage as u8;
        msg!("Exam submitted. Score: {}%", percentage);
        Ok(())
    }
}

// ------------------ CONTEXTS ------------------

#[derive(Accounts)]
pub struct RegisterUser<'info> {
    #[account(init, payer = authority, space = 8 + 32 + 64 + 1)]
    pub user: Account<'info, User>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateCourse<'info> {
    #[account(init, payer = lecturer, space = 8 + 64 + 32)]
    pub course: Account<'info, Course>,
    #[account(mut)]
    pub lecturer: Signer<'info>,
    /// CHECK: Owner wallet that receives 0.005 SOL reward
    #[account(mut)]
    pub owner: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateExam<'info> {
    #[account(init, payer = lecturer, space = 8 + 64 + 32 + 8 + 8)]
    pub exam: Account<'info, Exam>,
    #[account(mut)]
    pub lecturer: Signer<'info>,
    pub course: Account<'info, Course>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UploadQuestions<'info> {
    #[account(init, payer = lecturer, space = 8 + 32 + 1024)]
    pub qa: Account<'info, QuestionBank>,
    #[account(mut)]
    pub lecturer: Signer<'info>,
    pub exam: Account<'info, Exam>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EnrollCourse<'info> {
    #[account(init, payer = student, space = 8 + 32 + 32)]
    pub enrollment: Account<'info, Enrollment>,
    #[account(mut)]
    pub student: Signer<'info>,
    pub course: Account<'info, Course>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SubmitExam<'info> {
    #[account(mut)]
    pub student: Signer<'info>,
    pub exam: Account<'info, Exam>,
    pub qa: Account<'info, QuestionBank>,
    #[account(init, payer = student, space = 8 + 32 + 32 + 1)]
    pub result: Account<'info, ExamOutcome>,
    pub system_program: Program<'info, System>,
}

// ------------------ ACCOUNTS ------------------

#[account]
pub struct User {
    pub authority: Pubkey,
    pub name: String,
    pub role: UserRole,
}

// ✅ Fixed: UserRole now derives Copy
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum UserRole {
    Lecturer,
    Student,
}

#[account]
pub struct Course {
    pub title: String,
    pub lecturer: Pubkey,
}

#[account]
pub struct Exam {
    pub title: String,
    pub course: Pubkey,
    pub date: i64,
    pub duration: i64,
}

#[account]
pub struct QuestionBank {
    pub exam: Pubkey,
    pub questions: Vec<String>,
    pub answers: Vec<String>,
}

#[account]
pub struct Enrollment {
    pub student: Pubkey,
    pub course: Pubkey,
}

#[account]
pub struct ExamOutcome {
    pub student: Pubkey,
    pub exam: Pubkey,
    pub score: u8,
}

// ------------------ ERRORS ------------------

#[error_code]
pub enum ErrorCode {
    #[msg("User name cannot be empty.")]
    EmptyUserName,
    #[msg("Course title cannot be empty.")]
    EmptyCourseTitle,
    #[msg("Invalid exam details.")]
    InvalidExamDetails,
    #[msg("Questions and answers must be non-empty and of equal length.")]
    InvalidQuestionFormat,
    #[msg("Student answers count does not match question count.")]
    AnswerCountMismatch,
}