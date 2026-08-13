using System;
using System.Collections.Generic;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

namespace xvm
{
    internal class Program
    {
        static void Main(string[] args)
        {
            Console.WriteLine("Welcome to xvm 0.1");
            Console.WriteLine("press \"run filename\" to execute.");
            Console.WriteLine("press \"v\" to view all register state.");
            Console.WriteLine("press \"r\" to reset all register state.\n");
            Console.WriteLine("press \"exit\" or \"quit\" to exit.");
            Console.WriteLine();

            if (args.Length > 0)
            {
                RunFile(args[0]);
            }

            Actual();
        }

        private static int RunFile(string fileName)
        {
            fileName = System.IO.Path.GetFullPath(fileName);

            if (!System.IO.File.Exists(fileName) && (System.IO.Path.GetExtension(fileName) == ""))
            {
                fileName += ".x";
            }

            if (!System.IO.File.Exists(fileName))
            {
                Console.WriteLine("  error: file not found.");

                return -1;
            }

            string sourceProgram = System.IO.File.ReadAllText(fileName);
            string error = "";
            List<Token> tokens = Parser.LexicalAnalysis(sourceProgram, ref error);

            if (tokens == null)
            {
                Console.WriteLine(error);

                return -2;
            }

            //Parser.PrintTokens(tokens);

            List<Sentence> sentences = Parser.Parsing(tokens, ref error);

            if (sentences == null)
            {
                Console.WriteLine(error);

                return -3;
            }

            //Parser.PrintSentences(sentences);

            Interpreter.ResetRegisters();
            int result = Interpreter.Run(sentences, ref error);

            if (result < 0)
            {
                Console.WriteLine(error);
            }

            Console.WriteLine();

            return result;
        }

        private static void Actual()
        {
            Interpreter.ResetRegisters();
            string cmd = "";
            string error = "";

            while (true)
            {
                Application.DoEvents();

                error = "";
                Console.Write("> ");
                cmd = Console.ReadLine().Trim();

                if (String.IsNullOrEmpty(cmd))
                {
                    continue;
                }

                if ((String.Compare(cmd, "exit", true) == 0) || (String.Compare(cmd, "quit", true) == 0))
                {
                    return;
                }

                if (cmd.Trim().StartsWith("start debug", StringComparison.OrdinalIgnoreCase))
                {
                    int debugShowStackSize = 20;
                    int debugShowMemeorySize = 50;

                    string[] t_strs = cmd.Trim().Split(' ');

                    if (t_strs.Length == 4)
                    {
                        if (!int.TryParse(t_strs[2], out debugShowStackSize) || debugShowStackSize < 0 || debugShowStackSize > 1024)
                        {
                            debugShowStackSize = 20;
                        }

                        if (!int.TryParse(t_strs[3], out debugShowMemeorySize) || debugShowMemeorySize < 0 || debugShowMemeorySize > 0xFFFF)
                        {
                            debugShowMemeorySize = 50;
                        }
                    }

                    StartDebug(debugShowStackSize, debugShowMemeorySize);

                    continue;
                }

                if (String.Compare(cmd, "stop debug", true) == 0)
                {
                    StopDebug();

                    continue;
                }

                if (cmd.StartsWith("run ", StringComparison.OrdinalIgnoreCase))
                {
                    RunFile(cmd.Substring(4));
                    Interpreter.ResetRegisters();

                    continue;
                }

                if (String.Compare(cmd, "v", true) == 0)
                {
                    Interpreter.PrintRegisters();

                    continue;
                }

                if (String.Compare(cmd, "r", true) == 0)
                {
                    Interpreter.ResetRegisters();

                    continue;
                }

                List<Token> tokens = Parser.LexicalAnalysis(cmd, ref error);

                if (tokens == null)
                {
                    Console.WriteLine(error);

                    continue;
                }

                //Parser.PrintTokens(tokens);

                List<Sentence> sentences = Parser.Parsing(tokens, ref error);

                if (sentences == null)
                {
                    Console.WriteLine(error);

                    continue;
                }

                foreach (Sentence sentence in sentences)
                {
                    if ((sentence.type == SentenceType.Label) || (sentence.instruct.name == "jmp") || (sentence.instruct.name == "jnc"))
                    {
                        Console.WriteLine("  error: instruct not support.");

                        break;
                    }

                    if (Interpreter.Run(sentence, ref error) < 0)
                    {
                        Console.WriteLine(error);

                        break;
                    }

                    if ((sentence.instruct.name == "int") && (sentence.opt1.name == "10"))
                    {
                        Console.WriteLine();
                    }
                }
            }
        }

        private static void StartDebug(int debugShowStackSize, int debugShowMemeorySize)
        {
            Interpreter.isDebug = true;
            Interpreter.fd.Show();
            Interpreter.fd.Left = Screen.PrimaryScreen.Bounds.Width - Interpreter.fd.Width - 40;
            Interpreter.fd.Top = 20;
            Interpreter.fd.tbState.Text = "";
            Interpreter.debugShowStackSize = debugShowStackSize;
            Interpreter.debugShowMemeorySize = debugShowMemeorySize;
        }

        private static void StopDebug()
        {
            Interpreter.isDebug = false;
            Interpreter.fd.Hide();
        }
    }
}
