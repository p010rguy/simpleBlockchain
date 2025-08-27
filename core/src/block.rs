use chrono::prelude::*;
use serde::{Serialize, Deserialize}; 
use utils::coder;

#[derive(Serialize, Deserialize, Debug)]
pub struct BlockHeader{
    pub time: i64,
    pub tx_hash: String,
    pub pre_hash: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Block{
    pub header: BlockHeader,
    pub hash: String,
    pub data: String,
}

impl Block {
    fn set_hash(&mut self){
        let header = coder::my_serialize(&(self.header));
        self.hash = coder::get_hash(&header[..]);
    }

    pub fn new_block(data: String, pre_hash: String) -> Block{
        let transaction = coder::my_serialize(&data);
        let tx_hash = coder::get_hash(&transaction[..]);

        let mut block = Block{
            header: BlockHeader{
                time: Utc::now().timestamp(),
                tx_hash: tx_hash,
                pre_hash: pre_hash,
            },
            hash: "".to_string(),
            data: data,
        };
        block.set_hash();
        block
    }
}