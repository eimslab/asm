using System;
using System.Collections.Generic;
using System.Text;
using System.Reflection;
using System.Windows.Forms;

namespace xvm
{
    internal class Interpreter
    {
        public static FrmDebug fd = new FrmDebug(); 
        public static bool isDebug = false;
        public static int debugShowStackSize = 20;
        public static int debugShowMemeorySize = 50;

        static object[] Memeory = new object[0xFFFF];
        static object[] Stack = new object[1024];

        static object AX = new object();
        static object BX = new object();
        static object CX = new object();
        static object DX = new object();

        static long SP = -1;
        static long DS = 0;

        static long FLAG = 0;

        public static void ResetRegisters()
        {
            AX = "";
            BX = "";
            CX = "";
            DX = "";

            SP = -1;
            DS = 0;

            FLAG = 0;
        }

        private static object GetRegister(string name)
        {
            switch (name)
            {
                case "ax":
                    return AX;
                case "bx":
                    return BX;
                case "cx":
                    return CX;
                case "dx":
                    return DX;

                case "sp":
                    return SP;
                case "ds":
                    return DS;

                case "flag":
                    return FLAG;
            }

            return null;
        }

        private static object GetValue(Token token, ref string error)
        {
            error = "";

            if (token.type == TokenType.Long)
            {
                return long.Parse(token.name);
            }
            else if (token.type == TokenType.Double)
            {
                return double.Parse(token.name);
            }
            else if (token.type == TokenType.String)
            {
                return token.name.ToString();
            }
            else if ((token.type == TokenType.RegisterAddress) || (token.type == TokenType.NumericalAddress))
            {
                long address = DS;

                if (token.type == TokenType.RegisterAddress)
                {
                    address += (long)GetRegister(token.name);
                }
                else
                {
                    address += long.Parse(token.name);
                }

                if (address >= 0xFFFF)
                {
                    error = String.Format("  runtime error at: {0} row {1} col. memeory overflow at 0x{2:x}.", token.row, token.col, address);

                    return null;
                }

                if (Memeory[address] == null)
                {
                    return "";
                }
                else
                {
                    return Memeory[address];
                }
            }
            else if (token.type == TokenType.Register)
            {
                return GetRegister(token.name);
            }

            error = String.Format("  runtime error at: {0} row {1} col. {2} isn\'t a data unit.", token.row, token.col, token.name);

            return null;
        }

        private static int SetValue(Token token, object value, ref string error)
        {
            error = "";

            if ((token.type == TokenType.RegisterAddress) || (token.type == TokenType.NumericalAddress))
            {
                long address = DS;

                if (token.type == TokenType.RegisterAddress)
                {
                    address += (long)GetRegister(token.name);
                }
                else
                {
                    address += long.Parse(token.name);
                }

                if (address >= 0xFFFF)
                {
                    error = String.Format("  runtime error at: {0} row {1} col. memeory overflow at 0x{2:x}.", token.row, token.col, address);

                    return -1;
                }

                if (Memeory[address] == null)
                {
                    //Memeory[address] = new object();
                }

                Memeory[address] = value;
            }
            else if (token.type == TokenType.Register)
            {
                switch (token.name)
                {
                    case "ax":
                        AX = value;
                        break;
                    case "bx":
                        BX = value;
                        break;
                    case "cx":
                        CX = value;
                        break;
                    case "dx":
                        DX = value;
                        break;
                    case "sp":
                    case "flag":
                        error = String.Format("  runtime error at: {0} row {1} col. {2} is readonly.", token.row, token.col, token.name);

                        return -2;
                    case "ds":
                        if (!(value is long))
                        {
                            error = String.Format("  runtime error at: {0} row {1} col. {2} must be long type.", token.row, token.col, token.name);

                            return -3;
                        }

                        DS = (long)value;
                        break;
                    default:
                        error = String.Format("  runtime error at: {0} row {1} col. {2} isn\'t a data unit.", token.row, token.col, token.name);

                        return -4;
                }
            }

            return 0;
        }

        private static object Calculate(Token instruct, Token opt1, Token opt2, ref string error)
        {
            error = "";

            object value1 = GetValue(opt1, ref error);

            if (value1 == null)
            {
                return null;
            }

            object value2 = GetValue(opt2, ref error);

            if (value2 == null)
            {
                return null;
            }

            object value = null;

            switch (instruct.name)
            {
                case "add":
                    if ((value1 is string) || (value2 is string))
                    {
                        value = value1.ToString() + value2.ToString();
                    }
                    else if ((value1 is double) || (value2 is double))
                    {
                        value = (double)value1 + (double)value2;
                    }
                    else
                    {
                        value = (long)value1 + (long)value2;
                    }

                    break;
                case "sub":
                    if ((!(value1 is string) && (value2 is string)) || ((value1 is string) && (value2 is double)))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt2.row, opt2.col, opt2.name);

                        return null;
                    }
                    else if (value1 is string)
                    {
                        if (value2 is long)
                        {
                            long len = value1.ToString().Length - (long)value2;

                            if (len <= 0)
                            {
                                value = "";
                            }
                            else if (len > value1.ToString().Length)
                            {
                                value = value1.ToString();
                            }
                            else
                            {
                                value = value1.ToString().Substring(0, (int)len);
                            }
                        }
                        else
                        {
                            if (value1.ToString().EndsWith(value2.ToString()))
                            {
                                value = value1.ToString().Substring(0, value1.ToString().Length - value2.ToString().Length);
                            }
                            else
                            {
                                value = value1.ToString();
                            }
                        }
                    }
                    else if ((value1 is double) || (value2 is double))
                    {
                        value = (double)value1 - (double)value2;
                    }
                    else
                    {
                        value = (long)value1 - (long)value2;
                    }

                    break;
                case "mul":
                    if (((value1 is string) && !(value2 is long)) || (value2 is string))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt2.row, opt2.col, opt2.name);

                        return null;
                    }
                    else if (value1 is string)
                    {
                        string mul_old_str = value1.ToString();
                        string mul_new_str = "";

                        for (int i = 0; i < (long)value2; i++)
                        {
                            mul_new_str += mul_old_str;
                        }

                        value = mul_new_str;
                    }
                    else if ((value1 is double) || (value2 is double))
                    {
                        value = double.Parse(value1.ToString()) * double.Parse(value2.ToString());
                    }
                    else
                    {
                        value = (long)value1 * (long)value2;
                    }

                    break;
                case "div":
                    double div_value1, div_value2;

                    if (!double.TryParse(value1.ToString(), out div_value1))
                    {
                        {
                            error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt1.row, opt1.col, opt1.name);

                            return null;
                        }
                    }
                    else if (!double.TryParse(value2.ToString(), out div_value2))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt2.row, opt2.col, opt2.name);

                        return null;
                    }
                    else
                    {
                        if (div_value2 == 0)
                        {
                            error = String.Format("  runtime error at: {0} row {1} col. div zero.", opt2.row, opt2.col, opt2.name);

                            return null;
                        }

                        value = div_value1 / div_value2;
                    }

                    break;
                case "idv":
                    double idv_value1, idv_value2;

                    if (!double.TryParse(value1.ToString(), out idv_value1))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt1.row, opt1.col, opt1.name);

                        return null;
                    }
                    else if (!double.TryParse(value2.ToString(), out idv_value2))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt2.row, opt2.col, opt2.name);

                        return null;
                    }
                    else
                    {
                        if (idv_value2 == 0)
                        {
                            error = String.Format("  runtime error at: {0} row {1} col. idv zero.", opt2.row, opt2.col, opt2.name);

                            return null;
                        }

                        value = long.Parse(Math.Floor(idv_value1 / idv_value2).ToString());
                    }

                    break;
                case "mod":
                    if (!(value1 is long))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt1.row, opt1.col, opt1.name);

                        return null;
                    }
                    else if (!(value2 is long))
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. invalid data type.", opt2.row, opt2.col, opt2.name);

                        return null;
                    }
                    else
                    {
                        if ((long)value2 == 0)
                        {
                            error = String.Format("  runtime error at: {0} row {1} col. mod zero.", opt2.row, opt2.col, opt2.name);

                            return null;
                        }

                        value = (long)value1 % (long)value2;
                    }

                    break;
            }

            return value;
        }

        public static int Run(Sentence sentence, ref string error)
        {
            List<Sentence> sentences = new List<Sentence>();
            sentences.Add(sentence);

            return Run(sentences, ref error);
        }

        public static int Run(List<Sentence> sentences, ref string error)
        {
            int i = 0;
            while (i < sentences.Count)
            {
                Sentence sentence = sentences[i];

                if (sentence.type == SentenceType.Label)
                {
                    i++;

                    continue;
                }

                int next_pos;

                MethodInfo mi = typeof(Interpreter).GetMethod("Run_" + sentence.instruct.name, BindingFlags.NonPublic | BindingFlags.Static);
                object[] parameters = new object[] { sentence, i, error };
                next_pos = (int)mi.Invoke(null, parameters);

                if (isDebug)
                {
                    PrintDebug(sentence);

                    if (sentence.instruct.name != "int")
                    {
                        Console.ReadKey(true);
                    }
                }

                if (next_pos < 0)
                {
                    error = (string)parameters[2];

                    return next_pos;
                }
                else
                {
                    i = next_pos;
                }
            }

            return 0;
        }

        #region Run 辅助执行方法

        private static int Run_mov(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = GetValue(opt2, ref error);
            
            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_add(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_sub(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_mul(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_div(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_idv(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_mod(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value = Calculate(instruct, opt1, opt2, ref error);

            if (value == null)
            {
                return -1;
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_inc(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            object value1 = GetValue(opt1, ref error);

            if (value1 == null)
            {
                return -1;
            }

            object value = null;

            if (value1 is long)
            {
                value = (long)value1 + 1;
            }
            else if (value1 is double)
            {
                value = (double)value1 + 1;
            }
            else
            {
                value = value1.ToString() + "1";
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_dec(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            object value1 = GetValue(opt1, ref error);

            if (value1 == null)
            {
                return -1;
            }

            object value = null;

            if (value1 is long)
            {
                value = (long)value1 - 1;
            }
            else if (value1 is double)
            {
                value = (double)value1 - 1;
            }
            else
            {
                int len = value1.ToString().Length - 1;

                if (len <= 0)
                {
                    value = "";
                }
                else
                {
                    value = value1.ToString().Substring(0, len);
                }
            }

            int result = SetValue(opt1, value, ref error);

            if (result < 0)
            {
                return result;
            }

            return i + 1;
        }

        private static int Run_push(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            object value1 = GetValue(opt1, ref error);

            if (value1 == null)
            {
                return -1;
            }

            if (SP >= 1023)
            {
                error = String.Format("  runtime error at: {0} row {1} col. stack overflow at 0x{2:x}.", instruct.row, instruct.col, SP);

                return -2;
            }

            SP++;
            Stack[SP] = value1;

            return i + 1;
        }

        private static int Run_pop(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            if (SP < 0)
            {
                error = String.Format("  runtime error at: {0} row {1} col. stack is empty at 0x{2:x}.", instruct.row, instruct.col, SP);

                return -1;
            }

            object value = Stack[SP];
            SP--;

            if (opt1 != null)
            {
                int result = SetValue(opt1, value, ref error);

                if (result < 0)
                {
                    return result;
                }
            }

            return i + 1;
        }

        private static int Run_jmp(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            return int.Parse(opt1.name) + 1;
        }

        private static int Run_jnc(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            object value = CX;

            if (((value is string) && (value.ToString()!= "")) || ((value is double) && (double)value != 0) || ((value is long) && (long)value != 0))
            {
                return int.Parse(opt1.name) + 1;
            }

            return i + 1;
        }

        private static int Run_cmp(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;
            Token opt2 = sentence.opt2;

            object value1 = GetValue(opt1, ref error);

            if (value1 == null)
            {
                return -1;
            }

            object value2 = GetValue(opt2, ref error);

            if (value2 == null)
            {
                return -2;
            }

            if ((value1.GetType() != value2.GetType()) && ((value1 is string) || (value2 is string)))
            {
                error = String.Format("  runtime error at: {0} row {1} col. {2} type not matching.", opt2.row, opt2.col, opt2.name);

                return -3;
            }

            double result;

            if (value1 is string)
            {
                result = String.Compare(value1.ToString(), value2.ToString(), true);
            }
            else
            {
                result = double.Parse(value1.ToString()) - double.Parse(value2.ToString());
            }

            FLAG = (result > 0) ? 1 : ((result < 0) ? -1 : 0);

            return i + 1;
        }

        private static int Run_int(Sentence sentence, int i, ref string error)
        {
            error = "";

            Token instruct = sentence.instruct;
            Token opt1 = sentence.opt1;

            string input;

            switch (int.Parse(opt1.name))
            {
                case 1:
                    if (SP >= 1023)
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. stack overflow at 0x{2:x}.", instruct.row, instruct.col, SP);

                        return -1;
                    }

                    input = Console.ReadLine();
                    SP++;
                    Stack[SP] = input;

                    break;

                case 2:
                    if (SP >= 1023)
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. stack overflow at 0x{2:x}.", instruct.row, instruct.col, SP);

                        return -2;
                    }
            label_input:
                    input = Console.ReadLine();
                    long i_input = 0;
                    double d_input = 0.0;

                    if (long.TryParse(input, out i_input))
                    {
                        SP++;
                        Stack[SP] = i_input;
                    }
                    else if (double.TryParse(input, out d_input))
                    {
                        SP++;
                        Stack[SP] = d_input;
                    }
                    else
                    {
                        Console.WriteLine("  invalid input, please reinput: ");
                        goto label_input;
                    }

                    break;

                case 3:
                    if (SP >= 1023)
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. stack overflow at 0x{2:x}.", instruct.row, instruct.col, SP);

                        return -3;
                    }

                    SP++;
                    Stack[SP] = DateTime.Now.Ticks;

                    break;

                case 10:
                    if (SP < 0)
                    {
                        error = String.Format("  runtime error at: {0} row {1} col. stack is empty at 0x{2:x}.", instruct.row, instruct.col, SP);

                        return -4;
                    }

                    object value = Stack[SP];
                    SP--;

                    Console.Write(value.ToString());

                    break;

                case 11:
                    Console.WriteLine();

                    break;

                default:
                    error = String.Format("  runtime error at: {0} row {1} col. unknow int number {2}.", instruct.row, instruct.col, opt1.name);

                    return -5;
            }

            return i + 1;
        }

        public static void PrintRegisters()
        {
            Console.WriteLine("  all registers:\n");
            Console.WriteLine(String.Format("  AX:   [{0}] \t{1}", GetRegister("ax").GetType().Name, GetRegister("ax")));
            Console.WriteLine(String.Format("  BX:   [{0}] \t{1}", GetRegister("bx").GetType().Name, GetRegister("bx")));
            Console.WriteLine(String.Format("  CX:   [{0}] \t{1}", GetRegister("cx").GetType().Name, GetRegister("cx")));
            Console.WriteLine(String.Format("  DX:   [{0}] \t{1}", GetRegister("dx").GetType().Name, GetRegister("dx")));
            Console.WriteLine(String.Format("  SP:   [{0}] \t{1}", GetRegister("sp").GetType().Name, GetRegister("sp")));
            Console.WriteLine(String.Format("  DS:   [{0}] \t{1}", GetRegister("ds").GetType().Name, GetRegister("ds")));
            Console.WriteLine(String.Format("  FLAG: [{0}] \t{1}", GetRegister("flag").GetType().Name, GetRegister("flag")));
            Console.WriteLine();
        }

        #endregion

        public static void PrintDebug(Sentence sentence)
        {
            StringBuilder sb = new StringBuilder();

            sb.AppendLine(" Sentence:");
            sb.AppendLine();
            sb.AppendLine(String.Format(" row {0}, col {1}: [{2}] {3}, {4}", sentence.instruct.row, sentence.instruct.col, sentence.instruct.name, sentence.opt1 != null ? sentence.opt1.name : "", sentence.opt2 != null ? sentence.opt2.name : ""));
            sb.AppendLine();
            sb.AppendLine(" Registers:");
            sb.AppendLine();
            sb.AppendLine(String.Format(" AX:   [{0}] \t{1}", GetRegister("ax").GetType().Name, GetRegister("ax")));
            sb.AppendLine(String.Format(" BX:   [{0}] \t{1}", GetRegister("bx").GetType().Name, GetRegister("bx")));
            sb.AppendLine(String.Format(" CX:   [{0}] \t{1}", GetRegister("cx").GetType().Name, GetRegister("cx")));
            sb.AppendLine(String.Format(" DX:   [{0}] \t{1}", GetRegister("dx").GetType().Name, GetRegister("dx")));
            sb.AppendLine(String.Format(" SP:   [{0}] \t{1}", GetRegister("sp").GetType().Name, GetRegister("sp")));
            sb.AppendLine(String.Format(" DS:   [{0}] \t{1}", GetRegister("ds").GetType().Name, GetRegister("ds")));
            sb.AppendLine(String.Format(" FLAG: [{0}] \t{1}", GetRegister("flag").GetType().Name, GetRegister("flag")));
            sb.AppendLine();
            sb.AppendLine(" Stack:");
            sb.AppendLine();

            int stack_top = (int)SP + 1;
            stack_top = ((debugShowStackSize < stack_top) ? debugShowStackSize : stack_top);

            for (int i = stack_top - 1; i >= 0; i--)
            {
                sb.AppendLine(String.Format(" [{0}] \t{1}", i, Stack[i]));
            }

            sb.AppendLine();
            sb.AppendLine(" Memeory:");
            sb.AppendLine();

            for (int i = 0; i < debugShowMemeorySize; i++)
            {
                string t_hs = i.ToString("x").PadLeft(4, '0');
                sb.AppendLine(String.Format(" [0x{0:x}] \t{1}", t_hs, Memeory[i]));
            }


            fd.tbState.Text = sb.ToString();
            Application.DoEvents();
        }
    }
}
