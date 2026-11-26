//! A typedef inside a module is the module's own: its name resolves in that module, and two modules may give the same
//! name to different types.

mod common;

use common::sv_of;

#[test]
fn a_typedef_inside_a_module_gives_its_declarations_their_type() {
    let sv = sv_of(
        "module T(input logic clk, output logic [7:0] y);\n\
         \x20 typedef logic [7:0] byte_t;\n\
         \x20 byte_t r;\n\
         \x20 always_ff @(posedge clk) r <= 8'd1;\n\
         \x20 assign y = r;\n\
         endmodule\n",
    );
    assert!(sv.contains("logic [7:0] r;"), "{sv}");
}

#[test]
fn two_modules_can_give_the_same_name_to_different_types() {
    let sv = sv_of(
        "module A(output logic [3:0] y);\n\
         \x20 typedef logic [3:0] word_t;\n\
         \x20 word_t w;\n\
         \x20 assign w = 4'd1;\n\
         \x20 assign y = w;\n\
         endmodule\n\
         module B(output logic [15:0] y);\n\
         \x20 typedef logic [15:0] word_t;\n\
         \x20 word_t w;\n\
         \x20 assign w = 16'd1;\n\
         \x20 assign y = w;\n\
         endmodule\n",
    );
    assert!(sv.contains("logic [3:0] w;") && sv.contains("logic [15:0] w;"), "{sv}");
}

#[test]
fn an_enum_typedef_inside_a_module_gives_its_members_values() {
    let sv = sv_of(
        "module E(input logic clk, output logic [1:0] y);\n\
         \x20 typedef enum logic [1:0] { Idle, Go, Done } st_e;\n\
         \x20 st_e state;\n\
         \x20 always_ff @(posedge clk) state <= Go;\n\
         \x20 assign y = state;\n\
         endmodule\n",
    );
    assert!(sv.contains("st_e_Go = 1"), "{sv}");
    assert!(sv.contains("logic [1:0] state;"), "{sv}");
}

#[test]
fn a_struct_typedef_inside_a_module_is_hoisted_and_its_signal_uses_it() {
    let sv = common::sv_of(
        "module TS(input logic [7:0] a, output logic [3:0] y);\n\
         \x20 typedef struct packed { logic [3:0] hi; logic [3:0] lo; } pair_t;\n\
         \x20 pair_t p;\n\
         \x20 assign p = '{hi: a[7:4], lo: a[3:0]};\n\
         \x20 assign y = p.lo;\n\
         endmodule\n",
    );
    assert!(sv.contains("typedef struct packed {"), "the struct is declared once, at the file: {sv}");
    assert!(sv.contains("pair_t_pkg::pair_t p;"), "{sv}");
}

#[test]
fn an_anonymous_struct_declaration_in_a_module_gets_a_hoisted_type() {
    let sv = common::sv_of(
        "module AS(input logic [11:0] d, output logic [11:0] q);\n\
         \x20 struct packed {\n\
         \x20   logic [11:0] addr;\n\
         \x20   logic valid;\n\
         \x20 } reg_q, reg_d;\n\
         \x20 assign reg_d.addr = d;\n\
         \x20 assign reg_d.valid = 1'b1;\n\
         \x20 assign reg_q = reg_d;\n\
         \x20 assign q = reg_q.addr;\n\
         endmodule\n",
    );
    assert!(sv.contains("reg_q;") && sv.contains("reg_d;"), "{sv}");
    assert!(sv.contains("typedef struct packed {"), "{sv}");
}

#[test]
fn an_anonymous_enum_declaration_in_a_module_gets_a_hoisted_type() {
    let sv = common::sv_of(
        "module EN(input logic go, output logic [2:0] y);\n\
         \x20 enum logic [2:0] { IDLE, READ } state_d, state_q;\n\
         \x20 assign state_d = go ? READ : IDLE;\n\
         \x20 assign y = state_q;\n\
         endmodule\n",
    );
    assert!(sv.contains("localparam logic [2:0] ov_enum_state_d_2_IDLE = 0;"), "{sv}");
    assert!(sv.contains("logic [2:0] state_q;"), "{sv}");
}

#[test]
fn a_foreach_over_an_array_is_a_loop_over_its_elements() {
    let sv = common::sv_of(
        "module FE(input logic clk, input logic rst_ni, output logic [3:0] q);\n\
         \x20 logic [3:0] mem [4];\n\
         \x20 always_ff @(posedge clk or negedge rst_ni) begin\n\
         \x20   if (!rst_ni) begin\n\
         \x20     foreach (mem[i]) begin\n\
         \x20       mem[i] <= 4'd0;\n\
         \x20     end\n\
         \x20   end\n\
         \x20 end\n\
         \x20 assign q = mem[0];\n\
         endmodule\n",
    );
    assert!(sv.contains("for (int i = 0; i < 4; i++) begin"), "{sv}");
}

#[test]
fn a_localparam_type_holding_a_struct_is_a_hoisted_struct_named_by_it() {
    let sv = common::sv_of(
        "module LT(input logic [3:0] d, output logic [3:0] q);\n\
         \x20 localparam type cfg_t = struct packed {\n\
         \x20   logic [3:0] a;\n\
         \x20   logic v;\n\
         \x20 };\n\
         \x20 cfg_t r;\n\
         \x20 assign r = '{a: d, v: 1'b1};\n\
         \x20 assign q = r.a;\n\
         endmodule\n",
    );
    assert!(sv.contains("cfg_t_pkg::cfg_t r;"), "{sv}");
    assert!(sv.contains("} cfg_t;"), "{sv}");
}

#[test]
fn a_system_task_in_a_generate_branch_and_an_empty_statement_are_not_part_of_the_design() {
    let sv = common::sv_of(
        "module GF #(parameter bit BIG = 1'b1) (input logic [7:0] a, output logic [7:0] y);\n\
         \x20 if (BIG) assign y = a;\n\
         \x20 else $fatal(1, \"unsupported\");\n\
         \x20 always_comb begin\n\
         \x20   case (BIG)\n\
         \x20     1'b1: begin ; end\n\
         \x20     default: begin ; end\n\
         \x20   endcase\n\
         \x20 end\n\
         endmodule\n",
    );
    assert!(sv.contains("assign y = a;"), "{sv}");
}

#[test]
fn a_package_qualified_type_parameter_default_is_a_type() {
    let sv = common::sv_of(
        "package P; typedef logic [7:0] t; endpackage\n\
         module TP #(parameter type T = P::t) (input logic [7:0] a, output logic [7:0] y);\n\
         \x20 T r;\n\
         \x20 assign r = a;\n\
         \x20 assign y = r;\n\
         endmodule\n",
    );
    assert!(sv.contains("assign y = a;") || sv.contains("assign r = a;"), "{sv}");
}

#[test]
fn an_enum_member_with_a_sized_literal_has_that_value() {
    let sv = common::sv_of(
        "module SE(input logic clk, output logic [7:0] y);\n\
         \x20 typedef enum logic [7:0] { Idle = 8'h04, Go = 8'h05 } st_e;\n\
         \x20 st_e state;\n\
         \x20 always_ff @(posedge clk) state <= Go;\n\
         \x20 assign y = state;\n\
         endmodule\n",
    );
    assert!(sv.contains("st_e_Go = 5"), "{sv}");
}

#[test]
fn a_constant_that_is_an_enum_member_or_a_zero_struct_is_a_value() {
    let sv = common::sv_of(
        "package CP;
           typedef enum logic [2:0] { WT = 1, HP = 2 } ct_t;
           typedef struct packed { logic [3:0] a; logic v; } s_t;
           localparam ct_t D = WT;
           localparam s_t Z = s_t'(0);
         endpackage
         module CE(output logic [2:0] y);
           assign y = CP::D;
         endmodule
",
    );
    assert!(sv.contains("assign y ="), "{sv}");
}
