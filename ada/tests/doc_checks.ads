with AUnit.Test_Cases;

--  Checks of docs/ada.md and ada/alire.toml. The gate runs from the root.
package Doc_Checks is
   procedure Example_Matches_Page
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Every_Function_Is_On_Page
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);
end Doc_Checks;
