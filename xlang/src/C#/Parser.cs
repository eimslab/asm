using System;
using System.Collections.Generic;
using System.Text;
using System.Reflection;

namespace xvm
{
    internal class Parser
    {
        static string[] Keywords = new string[] { "mov", "add", "sub", "mul", "div", "idv", "mod", "inc", "dec", "push", "pop", "jmp", "jnc", "cmp", "int" };
        static string[] Registers = new string[] { "ax", "bx", "cx", "dx", "sp", "ds", "flag" };

        // 词法分析
        public static List<Token> LexicalAnalysis(string sourceProgram, ref string error)
        {
            error = "";
            sourceProgram += "\r\n";

            List<Token> tokens = new List<Token>();
            int row = 0;
            int col = -1;

            int state = 0;  // 0 空 1 标识符（11 关键词、12 寄存器、13 标签申明、14 标签转跳) 2 long 3 double 4 字符串 5 地址(51 寄存器地址 52 数值地址) 8 逗号
            string currentToken = "";

            #region 状态转换图

            /// 0       -> 空格回车 0
            ///         -> 结束 -> end
            ///         -> 字母 1
            ///         -> +,-,数字 2
            ///         -> .    3
            ///         -> "    4
            ///         -> [    5
            ///         -> ,    8 -> 增加 token -> 0
            ///
            /// 1       -> 字母、数字 1
            ///         -> 空格回车、逗号、结束 -> 1 完成 -> 判断是否 keyword、register -> 11，12 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
            ///         -> :    13 标签申明完成 -> 增加 token -> 0
            ///  
            /// 2       -> 数字 2
            ///         -> .    3
            ///         -> 空格回车、逗号、结束 -> 2 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
            /// 
            /// 3       -> 数字 3
            ///         -> 空格回车、逗号、结束 -> 3 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
            ///
            /// 4       -> 非"  未结束 -> 4(如果结束 -> 异常)
            ///         -> "    4 完成 -> 增加 token -> 0
            ///
            /// 5       -> 字母 51
            ///         -> 数字 52
            ///
            /// 51      -> 字母 51
            ///         -> ]    51 完成 -> 判断里面是否 register -> 增加 token -> 0
            ///
            /// 52      -> 数字 52
            ///         -> ]    52 完成 -> 增加 token -> 0

            #endregion

            for (int i = 0; i < sourceProgram.Length; i++)
            {
                char c = sourceProgram[i];

                #region 记录当前 row, col

                if (c == '\n')
                {
                    row++;
                    col = -1;
                }
                else
                {
                    col++;
                }

                #endregion

                switch (state)
                {
                    #region 状态 0 的转换图实现

                    case 0:
                        if (IsWhitespace(c))
                        {
                            continue;
                        }
                        else if (i == sourceProgram.Length - 1)
                        {
                            return tokens;
                        }
                        else if (char.IsLetter(c))
                        {
                            currentToken += c;
                            state = 1;
                        }
                        else if (char.IsDigit(c) || (c == '+') || (c == '-'))
                        {
                            currentToken += c;
                            state = 2;
                        }
                        else if (c == '.')
                        {
                            currentToken += c;
                            state = 3;
                        }
                        else if (c == '\"')
                        {
                            state = 4;
                        }
                        else if (c == '[')
                        {
                            state = 5;
                        }
                        else if (c == ',')
                        {
                            tokens.Add(new Token(row, col, TokenType.Delimiter, ","));
                            //state = 8;

                            currentToken = "";
                            state = 0;
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col.", row, col);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 1 的转换图实现

                    case 1:
                        if (char.IsLetter(c) || char.IsDigit(c))
                        {
                            currentToken += c;
                        }
                        else if (IsWhitespace(c) || (c == ',') || (i == sourceProgram.Length - 1))
                        {
                            if (IsArrayContains(Keywords, currentToken))
                            {
                                tokens.Add(new Token(row, col, TokenType.Instruct, currentToken.ToLower()));
                                currentToken = "";
                                state = 0;
                            }
                            else if (IsArrayContains(Registers, currentToken))
                            {
                                tokens.Add(new Token(row, col, TokenType.Register, currentToken.ToLower()));
                                currentToken = "";
                                state = 0;
                            }
                            else
                            {
                                tokens.Add(new Token(row, col, TokenType.LabelJump, currentToken.ToLower()));
                                currentToken = "";
                                state = 0;
                            }
                            //else
                            //{
                            //    error = String.Format("  token error at: {0} row {1} col. unknow instruct or register \"{2}\".", row, col, currentToken);

                            //    return null;
                            //}

                            if (c == ',')
                            {
                                tokens.Add(new Token(row, col, TokenType.Delimiter, ","));
                            }
                        }
                        else if (c == ':')
                        {
                            if (IsExistLable(tokens, currentToken))
                            {
                                error = String.Format("  token error at: {0} row {1} col. label \"{2}\" repeat.", row, col, currentToken);

                                return null;
                            }
                            else
                            {
                                tokens.Add(new Token(row, col, TokenType.Label, currentToken.ToLower()));
                                currentToken = "";
                                state = 0;
                            }
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col.", row, col);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 2 的转换图实现

                    case 2:
                        if (char.IsDigit(c))
                        {
                            currentToken += c;
                        }
                        else if (c == '.')
                        {
                            currentToken += c;
                            state = 3;
                        }
                        else if (IsWhitespace(c) || (c == ',') || (i == sourceProgram.Length - 1))
                        {
                            tokens.Add(new Token(row, col, TokenType.Long, currentToken));
                            currentToken = "";
                            state = 0;

                            if (c == ',')
                            {
                                tokens.Add(new Token(row, col, TokenType.Delimiter, ","));
                            }
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col. invalid numerical: \"{2}\".", row, col, currentToken + c);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 3 的转换图实现

                    case 3:
                        if (char.IsDigit(c))
                        {
                            currentToken += c;
                        }
                        else if (IsWhitespace(c) || (c == ',') || (i == sourceProgram.Length - 1))
                        {
                            tokens.Add(new Token(row, col, TokenType.Double, currentToken));
                            currentToken = "";
                            state = 0;

                            if (c == ',')
                            {
                                tokens.Add(new Token(row, col, TokenType.Delimiter, ","));
                            }
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col. invalid numerical: \"{2}\".", row, col, currentToken + c);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 4 的转换图实现

                    case 4:
                        if (c != '\"')
                        {
                            if (i == sourceProgram.Length - 1)
                            {
                                error = String.Format("  token error at: {0} row {1} col. string uncompleted: \"{2}\".", row, col, currentToken);

                                return null;
                            }

                            currentToken += c;
                        }
                        else
                        {
                            tokens.Add(new Token(row, col, TokenType.String, currentToken));
                            currentToken = "";
                            state = 0;
                        }

                        break;

                    #endregion

                    #region 状态 5 的转换图实现

                    case 5:
                        if (char.IsLetter(c))
                        {
                            currentToken += c;
                            state = 51;
                        }
                        else if (char.IsDigit(c))
                        {
                            currentToken += c;
                            state = 52;
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col. invalid address: \"{2}\".", row, col, currentToken + c);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 51 的转换图实现

                    case 51:
                        if (char.IsLetter(c))
                        {
                            currentToken += c;
                        }
                        else if (c == ']')
                        {
                            if (IsArrayContains(Registers, currentToken))
                            {
                                tokens.Add(new Token(row, col, TokenType.RegisterAddress, currentToken.ToLower()));
                                currentToken = "";
                                state = 0;
                            }
                            else
                            {
                                error = String.Format("  token error at: {0} row {1} col. invalid address: \"{2}\".", row, col, currentToken);

                                return null;
                            }
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col. invalid address: \"{2}\".", row, col, currentToken + c);

                            return null;
                        }

                        break;

                    #endregion

                    #region 状态 52 的转换图实现

                    case 52:
                        if (char.IsDigit(c))
                        {
                            currentToken += c;
                        }
                        else if (c == ']')
                        {
                            tokens.Add(new Token(row, col, TokenType.NumericalAddress, currentToken));
                            currentToken = "";
                            state = 0;
                        }
                        else
                        {
                            error = String.Format("  token error at: {0} row {1} col. invalid address: \"{2}\".", row, col, currentToken + c);

                            return null;
                        }

                        break;

                    #endregion
                }
            }

            return tokens;
        }

        // 语法分析
        public static List<Sentence> Parsing(List<Token> tokens, ref string error)
        {
            error = "";
            List<Sentence> sentences = new List<Sentence>();
            Dictionary<string, int> labels = new Dictionary<string, int>();     // 记录下所有的标签位置，避免了一“遍”

            int i = 0;
            while (i < tokens.Count)
            {
                Token token = tokens[i];

                if (token.type == TokenType.Label)
                {
                    sentences.Add(new Sentence(SentenceType.Label, token, null, null));
                    labels.Add(token.name, sentences.Count - 1);
                    i++;

                    continue;
                }

                if (token.type != TokenType.Instruct)
                {
                    error = String.Format("  syntax error at: {0} row {1} col. missing instruct: \"{2}\".", token.row, token.col, token.name);

                    return null;
                }

                int next_pos;

                MethodInfo mi = typeof(Parser).GetMethod("Parsing_" + token.name, BindingFlags.NonPublic | BindingFlags.Static);
                object[] parameters = new object[] { tokens, i, sentences, error };
                next_pos = (int)mi.Invoke(null, parameters);

                if (next_pos < 0)
                {
                    error = (string)parameters[3];

                    return null;
                }
                else
                {
                    i = next_pos;
                }
            }

            #region 重定向标签

            foreach (Sentence sentence in sentences)
            {
                if ((sentence.type == SentenceType.Instruct) && ((sentence.instruct.name == "jmp") || (sentence.instruct.name == "jnc")))
                {
                    bool found = false;

                    foreach (string str in labels.Keys)
                    {
                        if (String.Compare(str, sentence.opt1.name, true) == 0)
                        {
                            found = true;
                            sentence.opt1.name = labels[str].ToString();

                            break;
                        }
                    }

                    if (!found)
                    {
                        error = String.Format("  syntax error at: {0} row {1} col. missing label: \"{2}\".", sentence.opt1.row, sentence.opt1.col, sentence.opt1.name);

                        return null;
                    }
                }
            }

            #endregion

            return sentences;
        }

        #region LexicalAnalysis 辅助方法

        private static bool IsWhitespace(char c)
        {
            return (" 　\r\n\t\v".IndexOf(c) >= 0);
        }

        private static bool IsArrayContains(string[] src, string str)
        {
            foreach (string s in src)
            {
                if (String.Compare(s, str, true) == 0)
                {
                    return true;
                }
            }

            return false;
        }

        private static bool IsExistLable(List<Token> tokens, string name)
        {
            foreach (Token token in tokens)
            {
                if ((token.type == TokenType.Label) && (String.Compare(token.name, name, true) == 0))
                {
                    return true;
                }
            }

            return false;
        }

        internal static void PrintTokens(List<Token> tokens)
        {
            Console.WriteLine("  all tokens:\n");

            foreach (Token token in tokens)
            {
                Console.WriteLine(String.Format("  {0}, {1}:\t{2}\t-   {3}", token.row, token.col, token.type.ToString().PadRight(10, ' '), token.name));
            }

            Console.WriteLine();
        }

        #endregion

        #region Parsing 辅助方法

        private static int Parsing_mov(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mov target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if ((opt1.name == "ds") && (opt2.type != TokenType.Long))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds must be int type.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mov value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_add(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. add target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if ((opt1.name == "ds") && (opt2.type != TokenType.Long))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds must be int type.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. add value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_sub(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. sub target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if ((opt1.name == "ds") && (opt2.type != TokenType.Long))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds must be int type.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. sub value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_mul(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mul target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if ((opt1.name == "ds") && (opt2.type != TokenType.Long))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds must be int type.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mul value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_div(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. div target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if (opt1.name == "ds")
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds can\'t div.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. div value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }
            else if (opt2.type == TokenType.String)
            {
                double t_double;
                
                if (!double.TryParse(opt2.name, out t_double))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. div value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                    return -7;
                }
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_idv(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. div target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. idv value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -5;
            }
            else if (opt2.type == TokenType.String)
            {
                double t_double;

                if (!double.TryParse(opt2.name, out t_double))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. idv value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                    return -6;
                }
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_mod(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mod target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -4;
                }
                else if ((opt1.name == "ds") && (opt2.type != TokenType.Long))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. ds must be int type.", opt1.row, opt1.col, opt2.name);

                    return -5;
                }
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long))
            {
                error = String.Format("  syntax error at: {0} row {1} col. mod value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -6;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_inc(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. inc target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -3;
                }
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        private static int Parsing_dec(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress))
            {
                error = String.Format("  syntax error at: {0} row {1} col. dec target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if (opt1.type == TokenType.Register)
            {
                if ((opt1.name == "sp") || (opt1.name == "flag"))
                {
                    error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                    return -3;
                }
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        private static int Parsing_push(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress)
                && (opt1.type != TokenType.Long) && (opt1.type != TokenType.Double) && (opt1.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. push target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        private static int Parsing_pop(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            Token opt1 = null;

            if (tokens.Count - i >= 2)
            {
                opt1 = tokens[i + 1];

                if ((opt1.type == TokenType.Register) || (opt1.type == TokenType.NumericalAddress) || (opt1.type == TokenType.RegisterAddress))
                {
                    if (opt1.type == TokenType.Register)
                    {
                        if ((opt1.name == "sp") || (opt1.name == "flag"))
                        {
                            error = String.Format("  syntax error at: {0} row {1} col. {2} is readonly.", opt1.row, opt1.col, opt1.name);

                            return -1;
                        }
                    }
                }
                else
                {
                    opt1 = null;
                }
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + ((opt1 == null) ? 1 : 2);
        }

        private static int Parsing_jmp(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if (opt1.type != TokenType.LabelJump)
            {
                error = String.Format("  syntax error at: {0} row {1} col. jmp target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        private static int Parsing_jnc(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if (opt1.type != TokenType.LabelJump)
            {
                error = String.Format("  syntax error at: {0} row {1} col. jnc target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        private static int Parsing_cmp(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 4)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];
            Token delimiter = tokens[i + 2];
            Token opt2 = tokens[i + 3];

            if (delimiter.type != TokenType.Delimiter)
            {
                error = String.Format("  syntax error at: {0} row {1} col. missing delimiter: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            if ((opt1.type != TokenType.Register) && (opt1.type != TokenType.RegisterAddress) && (opt1.type != TokenType.NumericalAddress)
                && (opt1.type != TokenType.Long) && (opt1.type != TokenType.Double) && (opt1.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. cmp target error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -3;
            }

            if ((opt2.type != TokenType.Register) && (opt2.type != TokenType.RegisterAddress) && (opt2.type != TokenType.NumericalAddress)
                && (opt2.type != TokenType.Long) && (opt2.type != TokenType.Double) && (opt2.type != TokenType.String))
            {
                error = String.Format("  syntax error at: {0} row {1} col. cmp value error: \"{2}\".", opt1.row, opt1.col, opt2.name);

                return -4;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, opt2));

            return i + 4;
        }

        private static int Parsing_int(List<Token> tokens, int i, List<Sentence> sentences, ref string error)
        {
            error = "";

            if (tokens.Count - i < 2)
            {
                error = String.Format("  syntax error at: {0} row {1} col. sentences is not complete: \"{2}\".", tokens[i].row, tokens[i].col, tokens[i].name);

                return -1;
            }

            Token opt1 = tokens[i + 1];

            if (opt1.type != TokenType.Long)
            {
                error = String.Format("  syntax error at: {0} row {1} col. long number error: \"{2}\".", opt1.row, opt1.col, opt1.name);

                return -2;
            }

            sentences.Add(new Sentence(SentenceType.Instruct, tokens[i], opt1, null));

            return i + 2;
        }

        internal static void PrintSentences(List<Sentence> sentences)
        {
            Console.WriteLine("  all sentences:\n");

            int i = 0;
            foreach (Sentence sentence in sentences)
            {
                Console.WriteLine(String.Format("  {0}\t{1} {2}{3}{4}",
                    i++,
                    sentence.instruct.name + ((sentence.instruct.type == TokenType.Label) ? ":" : ""),
                    (sentence.opt1 != null) ? sentence.opt1.name : "",
                    (sentence.opt2 != null) ? ", " : "",
                    (sentence.opt2 != null) ? sentence.opt2.name : ""));
            }

            Console.WriteLine();
        }

        #endregion
    }
}