use anchor_lang::prelude::*;
pub enum MovieInstruction {
    AddMovieReview{
        title:String,
        rating:u8,
        description:String
    },
    UpdateMovieReview{
        title:String,
        rating:u8,
        description:String
    }
}
//Result enum take two arguments, but here we give only one argument
impl MovieInstruction{
    pub fn unpack(variant:u8,title:String,rating:u8,description:String)->Result<Self>{
        Ok(match variant{
            0=>Self::AddMovieReview{
                title:title,
                rating:rating,
                description:description
            },
            1=>Self::UpdateMovieReview{
                title:title,
                rating:rating,
                description:description
            },
            //what is this
            _=>return Err(ProgramError::InvalidInstructionData.into())//what is this
        })
    }
}