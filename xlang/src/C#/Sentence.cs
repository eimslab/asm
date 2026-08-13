using System;
using System.Collections.Generic;
using System.Text;

namespace xvm
{
    internal enum SentenceType
    {
        // 1 标签申明 2 包含指令的语句
        Label = 1,
        Instruct = 2
    }

    [Serializable]
    internal class Sentence
    {
        public SentenceType type;          // 1 标签， 2 指令
        public Token instruct;             // 指令或标签名称
        public Token opt1;                 // 操作数1
        public Token opt2;                 // 操作数2

        public Sentence(SentenceType type, Token instruct, Token opt1, Token opt2)
        {
            this.type = type;
            this.instruct = instruct;
            this.opt1 = opt1;
            this.opt2 = opt2;
        }
    }
}
