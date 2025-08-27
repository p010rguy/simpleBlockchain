use crate::block;

pub struct BlcokChain{
    pub blocks: Vec<block::Block>,
}

impl BlcokChain{
    pub fn add_block(&mut self, data: String){
        let pre_block = &self.blocks[self.blocks.len() - 1];
        let new_block = block::Block::new_block(data, pre_block.hash.clone());
        self.blocks.push(new_block);
    }

    fn genesis_block() -> block::Block{
        block::Block::new_block("This is genesis block.".to_string()
                                , "".to_string())
    }

    pub fn new_blockchain() -> BlcokChain{
        BlcokChain {
             blocks: vec![BlcokChain::genesis_block()],
        }
    }
}

