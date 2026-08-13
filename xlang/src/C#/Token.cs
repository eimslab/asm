using System;
using System.Collections.Generic;
using System.Text;

namespace xvm
{
    internal enum TokenType
    {
        // 0 空 1 标识符（11 关键词、12 寄存器、13 标签申明、14 标签转跳) 2 long 3 double 4 字符串 5 地址(51 寄存器地址 52 数值地址) 8 逗号
        Instruct = 11,
        Register = 12,
        Label = 13,
        LabelJump = 14,
        Long = 2,
        Double = 3,
        String = 4,
        RegisterAddress = 51,
        NumericalAddress = 52,
        Delimiter = 8
    }

    internal class Token
    {
        public int row;
        public int col;
        public TokenType type;
        public string name;

        public Token(int row, int col, TokenType type, string name)
        {
            this.row = row;
            this.col = col;
            this.type = type;
            this.name = name;
        }
    }
}
